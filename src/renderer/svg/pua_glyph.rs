//! 실제 공급 face가 있는 경우에만 호환 PUA 글리프를 선택한다.
use super::SvgRenderer;
use crate::renderer::TextStyle;
use std::borrow::Cow;

impl SvgRenderer {
    /// 원 수식 face의 바이트를 SVG에 임베딩할 때 실제 공급할 프로그램의
    /// coverage를 먼저 확인한다. CSS local()만으로는 원 face 공급을 보장하지 않는다.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn prepare_embedded_equation_font_coverage(&mut self, svg: &str) {
        use crate::renderer::equation::hancom_glyphs::{source_family, LEGACY_FAMILY};
        if !matches!(
            self.font_embed_mode,
            super::FontEmbedMode::Full | super::FontEmbedMode::Subset
        ) {
            return;
        }
        let print = self.profile == crate::paint::RenderProfile::Print;
        for usage in crate::renderer::svg_fragment::svg_text_font_usage(svg) {
            let family = usage.family.as_str();
            let source = source_family(family);
            // 인쇄 SVG는 현대 face의 사설 코드를 늘 공개 문자로 적는다. 구형 face는 코드가 공개 문자 '-'라
            // 임베드하는 face에 있으면 그대로 그린다.
            if source.is_none()
                || (print && source != Some(LEGACY_FAMILY))
                || self.source_font_coverage.has_style(family, false, false)
                || !self
                    .source_font_coverage_requests
                    .insert((usage.family.clone(), false, false))
            {
                continue;
            }
            let plan = super::plan_svg_font_file_lookup_with_fallback(
                family,
                &self.font_paths,
                false,
                false,
            );
            let chars = usage.text.chars().collect();
            let Some(path) = super::find_font_file_for_chars(&plan, &chars) else {
                continue;
            };
            if !path
                .metadata()
                .is_ok_and(|metadata| metadata.len() <= 32 * 1024 * 1024)
            {
                continue;
            }
            let Ok(bytes) = std::fs::read(path) else {
                continue;
            };
            let Some(data) = super::svg_selected_font_data(&bytes, family, &chars) else {
                continue;
            };
            let Ok(face) = ttf_parser::Face::parse(&data, 0) else {
                continue;
            };
            // 이름까지 일치하는 원 face만 PUA 의미를 증명한다. 다른 글꼴의 PUA는 무관하다.
            let exact = face.names().into_iter().any(|name| {
                matches!(name.name_id, 1 | 4 | 6 | 16)
                    && name
                        .to_string()
                        .or_else(|| std::str::from_utf8(name.name).ok().map(str::to_owned))
                        .is_some_and(|name| name.eq_ignore_ascii_case(family))
            });
            if exact {
                let _ = self.source_font_coverage.register(family, &data, 0);
            }
        }
    }

    pub(super) fn prepare_pua_glyphs(&mut self, text: &str, style: &TextStyle) {
        if !style.italic && !crate::renderer::contains_old_hangul_jamo(text) {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        for family in crate::renderer::internal_font_family_members(
            &crate::renderer::render_font_family_chain_for_weight(
                &style.font_family,
                style.is_visually_bold(),
            ),
        ) {
            if !style.italic
                && self
                    .source_font_coverage
                    .has_style(family, style.is_visually_bold(), false)
            {
                break;
            }
            if style.italic
                && self
                    .source_font_coverage
                    .text_faces
                    .select(
                        &crate::renderer::render_font_family_chain_for_weight(
                            &style.font_family,
                            style.is_visually_bold(),
                        ),
                        text,
                        style.is_visually_bold(),
                        true,
                    )
                    .is_some()
            {
                break;
            }
            if !self.source_font_coverage_requests.insert((
                family.to_owned(),
                style.is_visually_bold(),
                style.italic,
            )) {
                if !style.italic {
                    break;
                }
                continue;
            }
            let primary = family;
            let plan = super::plan_svg_font_file_lookup(
                primary,
                &self.font_paths,
                style.is_visually_bold(),
            );
            let italic = style
                .italic
                .then(|| {
                    super::system_fonts::italic_family_file(
                        &self.font_paths,
                        &[primary.to_owned()],
                        style.is_visually_bold(),
                        &std::collections::HashSet::new(),
                    )
                })
                .flatten();
            if let Some(file) = italic.or_else(|| super::find_font_file(&plan)) {
                if file.metadata().is_ok_and(|m| m.len() <= 32 * 1024 * 1024) {
                    if let Ok(bytes) = std::fs::read(file) {
                        let _ = self.source_font_coverage.register(primary, &bytes, 0);
                    }
                }
            }
            if !style.italic
                || self
                    .source_font_coverage
                    .text_faces
                    .select(
                        &crate::renderer::render_font_family_chain_for_weight(
                            &style.font_family,
                            style.is_visually_bold(),
                        ),
                        text,
                        style.is_visually_bold(),
                        true,
                    )
                    .is_some()
            {
                break;
            }
        }
        if self.font_embed_mode != super::FontEmbedMode::None {
            for (_, cluster) in crate::renderer::layout::split_into_clusters(text) {
                let glyph = display(&self.source_font_coverage, &cluster, style);
                if style.italic {
                    if let Some(face) = self.source_font_coverage.text_faces.select(
                        &crate::renderer::render_font_family_chain_for_weight(
                            &style.font_family,
                            style.is_visually_bold(),
                        ),
                        &glyph,
                        style.is_visually_bold(),
                        true,
                    ) {
                        self.font_codepoints
                            .entry(face.family.clone())
                            .or_default()
                            .extend(glyph.chars());
                        if face.slanted {
                            self.font_italic_styles
                                .insert((face.family, style.is_visually_bold()));
                        }
                    }
                }
                if let Some(ch) = self
                    .source_font_coverage
                    .glyph(&style.font_family, &cluster)
                {
                    for family in style.font_family.split(',').map(str::trim) {
                        self.font_codepoints
                            .entry(family.to_owned())
                            .or_default()
                            .insert(ch);
                    }
                }
            }
        }
    }
}

pub(super) fn display<'a>(
    coverage: &crate::renderer::pua_glyph::FontCoverage,
    text: &'a str,
    style: &TextStyle,
) -> Cow<'a, str> {
    coverage
        .glyph(&style.font_family, text)
        .map_or(Cow::Borrowed(text), |ch| Cow::Owned(ch.to_string()))
}
