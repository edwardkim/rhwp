//! 원 PUA를 실제 표시할 글꼴 공급과 세션 메트릭의 소유 경계.

use crate::{error::HwpError, renderer::kerning::ExactFontSlot};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};

use super::DocumentCore;

#[derive(Debug, Clone, Serialize)]
pub struct NativePuaFontRequest {
    pub family: String,
    pub paint_families: Vec<String>,
    pub bold: bool,
    pub italic: bool,
    /// 같은 이름의 원본 TrueType 프로그램만 허용하는 공급 요청이다.
    /// 파일의 미분류 글꼴 비트를 TTF 선언으로 바꾸는 필드가 아니다.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub source_ttf: bool,
    /// 리터럴 공백의 프로그램은 PUA 기호 fallback과 별도로 선택한다.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub literal_figure_space: bool,
}

impl DocumentCore {
    /// HFT 표시 프로그램과 폭 표가 없는 원본 TrueType 프로그램을 구분해 요청한다.
    pub fn native_otf_font_requests(&self) -> Vec<NativePuaFontRequest> {
        use super::queries::rendering::{
            collect_exact_font_slots_from_paragraphs_selected, ExactFontSlotSelection,
        };
        let mut missing_slots = HashSet::new();
        let mut work = 1_000_000;
        let selection = ExactFontSlotSelection::MissingAlphabeticMetric(&self.styles);
        for section in &self.document.sections {
            collect_exact_font_slots_from_paragraphs_selected(
                &section.paragraphs,
                &mut missing_slots,
                &mut work,
                0,
                selection,
            );
            for master in &section.section_def.master_pages {
                collect_exact_font_slots_from_paragraphs_selected(
                    &master.paragraphs,
                    &mut missing_slots,
                    &mut work,
                    0,
                    selection,
                );
            }
        }
        let mut requests = BTreeMap::new();
        for (style_id, style) in self.styles.char_styles.iter().enumerate() {
            for lang in 0..crate::renderer::style_resolver::LANG_COUNT {
                let natural_hangul = lang == 0 && style.selected_natural_hangul_truetype;
                let source_ttf = natural_hangul
                    || self
                        .styles
                        .requests_original_truetype(style_id as u32, lang);
                let family = style.font_family_for_lang(lang);
                let primary = family.split(',').next().unwrap_or(family).trim();
                let needs_ttf = source_ttf
                    && (natural_hangul
                        || missing_slots.contains(&ExactFontSlot::new(style_id as u32, lang))
                        || crate::renderer::font_metrics_data::find_metric(
                            primary,
                            false,
                            style.italic,
                        )
                        .is_none());
                let original_request = self.styles.allows_native_otf_metrics(style_id as u32, lang)
                    && (style.source_hft_for_lang(lang) || needs_ttf);
                // 검증용 TrueType 공급은 기존 HFT 및 자연 폭 요청과 별도다.
                let tracking_request = style.requests_h2gtrm_bold_tracking(lang);
                for source_ttf in [
                    original_request.then_some(source_ttf),
                    tracking_request.then_some(true),
                ]
                .into_iter()
                .flatten()
                {
                    requests
                        .entry((family.to_owned(), style.bold, style.italic, source_ttf))
                        .or_insert_with(|| NativePuaFontRequest {
                            paint_families: crate::renderer::render_font_family_names_for_weight(
                                family, style.bold,
                            ),
                            family: family.to_owned(),
                            bold: style.bold,
                            italic: style.italic,
                            source_ttf,
                            literal_figure_space: false,
                        });
                }
            }
        }
        requests.into_values().collect()
    }

    /// Skia 없는 CLI에서도 명시한 원본 TrueType의 폭을 쪽 나눔 전에 적용한다.
    /// 대체 글꼴이나 다른 family의 표시 이름을 조판 근거로 쓰지 않는다.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn prepare_pdf_custom_fonts(
        &mut self,
        paths: &[std::path::PathBuf],
    ) -> Result<bool, HwpError> {
        use crate::renderer::font_paths;
        use usvg::fontdb::{Database, Family, Query, Style};
        let dirs = font_paths::custom_font_dirs(paths);
        if dirs.is_empty() {
            return Ok(false);
        }
        let mut db = Database::new();
        for path in font_paths::scan_native_custom_font_files(&dirs)
            .files
            .into_iter()
            .flatten()
        {
            let _ = db.load_font_file(path);
        }
        font_paths::retain_fontdb_family_aliases(&mut db);
        self.prepare_native_otf_fonts_with(|request| {
            if !request.source_ttf {
                return None;
            }
            let name = request.family.split(',').next()?.trim();
            let id = db.query(&Query {
                families: &[Family::Name(name)],
                style: if request.italic {
                    Style::Italic
                } else {
                    Style::Normal
                },
                ..Query::default()
            })?;
            db.with_face_data(id, |bytes, index| {
                (bytes.len() <= 32 * 1024 * 1024
                    && !crate::renderer::native_pua_fonts::is_cff_program(bytes, index))
                .then(|| (bytes.to_vec(), index))
            })?
        })
    }

    /// 원본 HFT 슬롯에서 paint가 실제 선택한 OTF만 세션에 등록한다.
    pub fn prepare_native_otf_fonts_with(
        &mut self,
        mut provider: impl FnMut(&NativePuaFontRequest) -> Option<(Vec<u8>, u32)>,
    ) -> Result<bool, HwpError> {
        self.prepare_native_otf_fonts_multiple_with(|request| {
            provider(request).into_iter().collect()
        })
    }

    /// 같은 family의 분할 프로그램을 paint 후보 순서대로 공급한다.
    pub(crate) fn prepare_native_otf_fonts_multiple_with(
        &mut self,
        mut provider: impl FnMut(&NativePuaFontRequest) -> Vec<(Vec<u8>, u32)>,
    ) -> Result<bool, HwpError> {
        let mut fonts = (*self.native_pua_fonts).clone();
        fonts.clear_otf();
        for request in self.native_otf_font_requests() {
            for (bytes, index) in provider(&request) {
                // 표시용 full name·별칭으로 적재한 fallback을 원본 family의
                // 자연 전진으로 인증하지 않는다. Native와 WASM 공급자에 같은
                // 경계를 적용하며, HFT 표시 프로그램의 대체 계약은 유지한다.
                if request.source_ttf
                    && !original_program_owns_family(&bytes, index, &request.family)
                {
                    continue;
                }
                // 범위를 넘거나 읽을 수 없는 face는 원본 HFT 경로를 유지한다.
                let _ = fonts.register_otf_for_source(
                    &request.family,
                    request.bold,
                    request.italic,
                    request.source_ttf,
                    &bytes,
                    index,
                );
            }
        }
        let changed = fonts != *self.native_pua_fonts;
        if changed {
            self.native_pua_fonts = std::sync::Arc::new(fonts);
            self.refresh_native_pua_font_layout();
        }
        Ok(changed)
    }
    /// 동기 공급자는 요청마다 준비한 한 프로그램만 빌려 주고, 배치는 한 번 재구성한다.
    pub fn prepare_native_pua_fonts_with(
        &mut self,
        mut provider: impl FnMut(&NativePuaFontRequest) -> Option<(Vec<u8>, u32)>,
    ) -> Result<bool, HwpError> {
        let mut fonts = crate::renderer::native_pua_fonts::NativePuaFonts::default();
        for request in self.native_pua_font_requests() {
            if let Some((bytes, index)) = provider(&request) {
                if request.literal_figure_space {
                    fonts.register_literal_space_for_source(
                        &request.family,
                        request.bold,
                        request.italic,
                        request.source_ttf,
                        &bytes,
                        index,
                    )
                } else {
                    fonts.register_for_source(
                        &request.family,
                        request.bold,
                        request.italic,
                        request.source_ttf,
                        &bytes,
                        index,
                    )
                }
                .map_err(|message| HwpError::RenderError(message.into()))?;
            }
        }
        let changed = fonts != *self.native_pua_fonts;
        if changed {
            self.native_pua_fonts = std::sync::Arc::new(fonts);
            self.refresh_native_pua_font_layout();
        }
        Ok(changed)
    }
    /// 기존 bounded source traversal로 실제 PUA를 쓰는 슬롯만 조회한다.
    /// 뒤늦은 paint-time 검색이나 모든 글자 모양의 글꼴 선등록을 하지 않는다.
    pub fn native_pua_font_requests(&self) -> Vec<NativePuaFontRequest> {
        use super::queries::rendering::{
            collect_exact_font_slots_from_paragraphs_selected, ExactFontSlotSelection,
        };
        let mut requests = BTreeMap::new();
        let mut work = 1_000_000;
        for (filter, literal_figure_space) in [
            (ExactFontSlotSelection::NativePua(&self.styles), false),
            (ExactFontSlotSelection::LiteralFigureSpace, true),
        ] {
            let mut slots = HashSet::<ExactFontSlot>::new();
            for section in &self.document.sections {
                collect_exact_font_slots_from_paragraphs_selected(
                    &section.paragraphs,
                    &mut slots,
                    &mut work,
                    0,
                    filter,
                );
                for master in &section.section_def.master_pages {
                    collect_exact_font_slots_from_paragraphs_selected(
                        &master.paragraphs,
                        &mut slots,
                        &mut work,
                        0,
                        filter,
                    );
                }
            }
            for slot in slots {
                if self
                    .styles
                    .has_exact_font_source(slot.char_shape_id, slot.language_index)
                {
                    continue;
                }
                if let Some(style) = self.styles.char_styles.get(slot.char_shape_id as usize) {
                    let family = style.font_family_for_lang(slot.language_index).to_owned();
                    requests
                        .entry((
                            family.clone(),
                            style.bold,
                            style.italic,
                            literal_figure_space,
                            style.source_ttf_for_lang(slot.language_index),
                        ))
                        .or_insert(NativePuaFontRequest {
                            paint_families: crate::renderer::render_font_family_names_for_weight(
                                &family, style.bold,
                            ),
                            family,
                            bold: style.bold,
                            italic: style.italic,
                            source_ttf: style.source_ttf_for_lang(slot.language_index),
                            literal_figure_space,
                        });
                }
            }
        }
        requests.into_values().collect()
    }

    /// 공급자는 이 family/style을 paint에 준비한 실제 SFNT bytes를 전달한다.
    /// bytes는 읽기만 하며 저장·문서 직렬화·다른 family로의 복사를 하지 않는다.
    pub fn register_native_pua_font(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, HwpError> {
        let mut fonts = (*self.native_pua_fonts).clone();
        let changed = fonts
            .register(family, bold, italic, bytes, face_index)
            .map_err(|message| HwpError::RenderError(message.into()))?;
        let supported = fonts.get(family, bold, italic).is_some();
        if changed {
            self.native_pua_fonts = std::sync::Arc::new(fonts);
            self.refresh_native_pua_font_layout();
        }
        Ok(supported)
    }

    /// 원본 슬롯 유형을 함께 지정해 같은 family의 다른 프로그램과 분리한다.
    pub fn register_native_pua_font_for_source(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        source_ttf: bool,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, HwpError> {
        let mut fonts = (*self.native_pua_fonts).clone();
        let changed = fonts
            .register_for_source(family, bold, italic, source_ttf, bytes, face_index)
            .map_err(|message| HwpError::RenderError(message.into()))?;
        let supported = fonts.has_program_for_source(family, bold, italic, source_ttf);
        if changed {
            self.native_pua_fonts = std::sync::Arc::new(fonts);
            self.refresh_native_pua_font_layout();
        }
        Ok(supported)
    }

    /// 실제 리터럴 공백에 선택한 SFNT만 별도 세션 메트릭으로 공급한다.
    pub fn register_literal_figure_space_font(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, HwpError> {
        let mut fonts = (*self.native_pua_fonts).clone();
        let changed = fonts
            .register_literal_space(family, bold, italic, bytes, face_index)
            .map_err(|message| HwpError::RenderError(message.into()))?;
        let supported = fonts.literal_space_em(family, bold, italic).is_some();
        if changed {
            self.native_pua_fonts = std::sync::Arc::new(fonts);
            self.refresh_native_pua_font_layout();
        }
        Ok(supported)
    }

    /// 리터럴 공백의 실제 프로그램도 원본 슬롯 유형별로 구분한다.
    pub fn register_literal_figure_space_font_for_source(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        source_ttf: bool,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, HwpError> {
        let mut fonts = (*self.native_pua_fonts).clone();
        let changed = fonts
            .register_literal_space_for_source(family, bold, italic, source_ttf, bytes, face_index)
            .map_err(|message| HwpError::RenderError(message.into()))?;
        let supported = fonts.has_literal_space_for_source(family, bold, italic, source_ttf);
        if changed {
            self.native_pua_fonts = std::sync::Arc::new(fonts);
            self.refresh_native_pua_font_layout();
        }
        Ok(supported)
    }

    /// 호스트 글꼴 세대가 바뀌면 원 PUA 결정과 파생 배치를 함께 폐기한다.
    pub fn clear_native_pua_fonts(&mut self) {
        self.native_pua_fonts = Default::default();
        self.refresh_native_pua_font_layout();
    }

    /// 글꼴 공급은 원본/명시 exact registry를 다시 읽거나 지우는 문서 교체가 아니다.
    fn refresh_native_pua_font_layout(&mut self) {
        self.rebuild_resolved_styles();
        self.refresh_exact_font_measurement_contexts();
        self.recompose_all_with_horizontal_shaping();
        self.mark_all_sections_dirty();
        self.measured_tables.clear();
        self.measured_sections.clear();
        self.dirty_paragraphs.clear();
        self.para_column_map.clear();
        self.invalidate_page_tree_cache();
        self.overflow_links_cache.borrow_mut().clear();
        self.paginate_if_needed();
    }
}

fn original_program_owns_family(bytes: &[u8], index: u32, family: &str) -> bool {
    let primary = family.split(',').next().unwrap_or("").trim();
    let Ok(face) = ttf_parser::Face::parse(bytes, index) else {
        return false;
    };
    !primary.is_empty()
        && face.names().into_iter().any(|name| {
            matches!(
                name.name_id,
                ttf_parser::name_id::FAMILY
                    | ttf_parser::name_id::TYPOGRAPHIC_FAMILY
                    | ttf_parser::name_id::WWS_FAMILY
                    | ttf_parser::name_id::POST_SCRIPT_NAME
            ) && name
                .to_string()
                .is_some_and(|name| name.trim().eq_ignore_ascii_case(primary))
        })
}
