use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock};

use skia_safe::{FontMgr, FontStyle, Typeface};
use unicode_properties::{GeneralCategory, UnicodeGeneralCategory};

use super::font_catalog::TypefaceCatalog;
use crate::renderer::composer::MAPPED_SYMBOL_FONT;
use crate::renderer::{
    base_family_without_weight_suffix, generic_fallback_for_weight, installed_render_font_aliases,
    internal_font_family_members,
};

#[derive(Clone, Default)]
pub(super) struct SystemFontFamilies {
    names: Arc<HashSet<String>>,
    preferred_truetype: RefCell<HashMap<FontLookupKey, Option<Typeface>>>,
    /// name ID 6을 찾으려고 연 face. 글꼴 관리자의 family 자리마다 한 번만 연다.
    postscript_faces: Arc<Mutex<HashMap<usize, Vec<(String, Typeface)>>>>,
}

impl SystemFontFamilies {
    pub(super) fn sorted_names(&self) -> Vec<String> {
        let mut names: Vec<_> = self.names.iter().cloned().collect();
        names.sort_unstable();
        names
    }

    fn installed_family_name<'a>(&'a self, requested: &'a str) -> Option<&'a str> {
        if self.names.contains(requested) {
            return Some(requested);
        }
        let mut matches = self
            .names
            .iter()
            .filter(|name| name.eq_ignore_ascii_case(requested));
        let first = matches.next()?;
        // If two installed names differ only in case, let the OS resolve the request.
        Some(if matches.next().is_none() {
            first.as_str()
        } else {
            requested
        })
    }

    /// Resolving the OS-selected outline may read an entire TTC on Windows.
    /// Both the selected face and a miss are stable for this catalog and style.
    fn preferred_truetype(
        &self,
        font_mgr: &FontMgr,
        family: &str,
        style: FontStyle,
    ) -> Option<Typeface> {
        let key = FontLookupKey {
            family: family.to_owned(),
            style: FontStyleCacheKey::new(style),
        };
        if let Some(face) = self.preferred_truetype.borrow().get(&key) {
            return face.clone();
        }
        let selected = font_mgr
            .match_family_style(family, style)
            .filter(|face| !is_placeholder_typeface(face) && typeface_is_truetype(face))
            .or_else(|| {
                matching_system_programs(font_mgr, family, style)
                    .into_iter()
                    .find(typeface_is_truetype)
            });
        let mut cache = self.preferred_truetype.borrow_mut();
        if cache.len() >= crate::renderer::font_paths::MAX_NATIVE_CUSTOM_FONT_FILES {
            cache.clear();
        }
        cache.insert(key, selected.clone());
        selected
    }

    fn postscript_face(&self, font_mgr: &FontMgr, requested: &str) -> Option<Typeface> {
        // OpenType name ID 6은 공백·비ASCII·PostScript 구분 문자를 허용하지 않는다.
        // 일반 family의 이름 수용과 구별하며 없는 한국어 family를 색인하지 않는다.
        if requested.is_empty()
            || !requested
                .bytes()
                .all(|byte| (33..=126).contains(&byte) && !b"[](){}<>/%".contains(&byte))
        {
            return None;
        }
        // family와 다른 식별자다. FULL_NAME이나 추측한 접미사를 색인하지 않는다.
        // 스타일 목록과 face를 여는 비용이 크다. 설치 파일의 이름은 데이터베이스가 이미
        // 읽었으므로 그 이름을 가진 family와 데이터베이스가 모르는 family만 연다.
        with_system_programs(|programs| {
            let known = programs.families(|_| true);
            let declaring = programs.families_declaring(requested);
            self.face_named(font_mgr, requested, |family| {
                declaring.contains(family) || !known.contains(family)
            })
            .or_else(|| {
                // 가변 글꼴의 이름 붙은 인스턴스와 표준 글꼴 폴더 밖의 같은 family 파일은
                // 데이터베이스에 없다. 이름이 그 접두사나 family로 시작하는 family만 연다.
                let prefixing = programs.families_prefixing(requested);
                self.face_named(font_mgr, requested, |family| prefixing.contains(family))
            })
            .or_else(|| {
                // 설치된 이름인데 여기까지 왔다면 글꼴 관리자가 파일과 다른 family로 묶은
                // face이므로(DirectWrite의 WWS family) 모두 연다.
                if declaring.is_empty() {
                    return None;
                }
                self.face_named(font_mgr, requested, |_| true)
            })
        })
    }

    /// 같은 이름을 여러 family가 가지면 글꼴 관리자가 먼저 열거하는 face를 고른다.
    fn face_named(
        &self,
        font_mgr: &FontMgr,
        requested: &str,
        selected: impl Fn(&str) -> bool,
    ) -> Option<Typeface> {
        let mut opened = self
            .postscript_faces
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        (0..font_mgr.count_families())
            .filter(|family| selected(&font_mgr.family_name(*family)))
            .find_map(|family| {
                opened
                    .entry(family)
                    .or_insert_with(|| named_faces(font_mgr, family))
                    .iter()
                    .find(|(name, _)| name == requested)
                    .map(|(_, face)| face.clone())
            })
    }
}

fn named_faces(font_mgr: &FontMgr, family: usize) -> Vec<(String, Typeface)> {
    let mut styles = font_mgr.new_style_set(family);
    (0..styles.count())
        .filter_map(|style| {
            let face = styles.new_typeface(style)?;
            crate::diagnostics::perf_counters::record_skia_postscript_name_read();
            Some((face.post_script_name()?, face))
        })
        .collect()
}

/// `HappinessSansVF_900wght`는 family `Happiness Sans VF`의 영문자·숫자로 시작한다.
fn starts_with_family(postscript_name: &str, family: &str) -> bool {
    let mut name = postscript_name.bytes().filter(u8::is_ascii_alphanumeric);
    family.is_ascii()
        && family
            .bytes()
            .filter(u8::is_ascii_alphanumeric)
            .all(|byte| {
                name.next()
                    .is_some_and(|other| other.eq_ignore_ascii_case(&byte))
            })
}

pub(super) fn font_style_for_text(style: &crate::renderer::TextStyle) -> FontStyle {
    let weight = match style.css_font_weight() {
        Some("bold") => 700,
        Some("300") => 300,
        Some("500") => 500,
        _ => 400,
    };
    FontStyle::new(
        skia_safe::font_style::Weight::from(weight),
        skia_safe::font_style::Width::NORMAL,
        if style.italic {
            skia_safe::font_style::Slant::Italic
        } else {
            skia_safe::font_style::Slant::Upright
        },
    )
}

pub(super) fn match_supplied_family(
    families: &TypefaceCatalog,
    family: &str,
    requested: FontStyle,
) -> Option<Typeface> {
    families.candidates(family, requested).into_iter().next()
}

#[derive(Clone)]
pub(super) struct TypefaceCandidate {
    pub(super) typeface: Typeface,
    pub(super) source: &'static str,
    pub(super) declared: bool,
    /// 본문 후보가 모두 실패한 뒤에만 쓰는 공통 그림 문자 family에서 온 face다.
    pictograph: bool,
    family_order: usize,
}

impl TypefaceCandidate {
    /// 독립적인 원본 face는 그 요청의 첫 family다. 내부 정렬 키를 호출자가 복제하지 않는다.
    pub(super) fn primary(typeface: Typeface, source: &'static str) -> Self {
        Self {
            typeface,
            source,
            declared: true,
            pictograph: false,
            family_order: 0,
        }
    }
}

/// A supplied face has one Skia primary name, but its SFNT naming table may
/// declare localized or typographic family names for that same program.
/// Match family records only: a full face or PostScript name is not a family.
pub(super) fn supplied_family_names(data: &[u8], face_index: u32, primary: &str) -> Vec<String> {
    let mut families = vec![primary.to_string()];
    // Read the same collection face that the bounded catalog constructed.
    if let Ok(face) = ttf_parser::Face::parse(data, face_index) {
        for name in face.names() {
            if !is_family_name_record(name.name_id) {
                continue;
            }
            if let Some(family) = name.to_string() {
                let family = family.trim();
                if !family.is_empty() && !families.iter().any(|name| name == family) {
                    families.push(family.to_string());
                }
            }
        }
    }
    families
}

fn is_family_name_record(id: u16) -> bool {
    matches!(
        id,
        ttf_parser::name_id::FAMILY
            | ttf_parser::name_id::TYPOGRAPHIC_FAMILY
            | ttf_parser::name_id::WWS_FAMILY
    )
}

/// 실제 선택된 face의 family 레코드로 요청 계열 소속을 확인한다.
pub(super) fn typeface_declares_family(typeface: &Typeface, requested: &str) -> bool {
    let primary = typeface.family_name();
    if primary.eq_ignore_ascii_case(requested) {
        return true;
    }
    // DWrite exposes tables for the selected TTC face. A localized name
    // lookup needs only that face's name records, not the other outlines.
    if let Some(data) = typeface.copy_table_data(u32::from_be_bytes(*b"name")) {
        if let Some(table) = ttf_parser::name::Table::parse(data.as_bytes()) {
            return table.names.into_iter().any(|name| {
                is_family_name_record(name.name_id)
                    && name.to_string().is_some_and(|value| {
                        !value.trim().is_empty() && value.trim().eq_ignore_ascii_case(requested)
                    })
            });
        }
    }
    let matches = |data: &[u8], index| {
        supplied_family_names(data, index, &primary)
            .iter()
            .any(|family| family.eq_ignore_ascii_case(requested))
    };
    if let Some((data, index)) = typeface.to_existing_font_data() {
        return matches(data.as_bytes(), index);
    }
    typeface
        .to_font_bytes()
        .is_some_and(|(bytes, index)| matches(&bytes, index))
}

pub(super) fn text_family_candidates(requested: &str) -> Vec<String> {
    text_family_candidates_for_weight(requested, false)
}

fn text_family_candidates_for_weight(requested: &str, bold: bool) -> Vec<String> {
    text_family_candidates_for_selection(requested, bold, false)
}

fn text_family_candidates_for_selection(
    requested: &str,
    bold: bool,
    explicit_glyph_fallbacks: bool,
) -> Vec<String> {
    let declared = declared_family_candidates(requested);
    let mut families = if explicit_glyph_fallbacks {
        // Canvas와 같은 계약: 명시한 glyph 공급자를 일반 표시 별칭이 선점하지 않는다.
        // 주 face의 실제 hit는 첫 위치에 남기며 일반 환경의 별칭 순서는 바꾸지 않는다.
        let mut selected: Vec<String> = Vec::new();
        for family in internal_font_family_members(requested)
            .into_iter()
            .map(str::to_owned)
            .chain(declared)
        {
            if !selected.contains(&family) {
                selected.push(family);
            }
        }
        selected
    } else {
        declared
    };
    let requested_members = internal_font_family_members(requested);
    // SVG/Canvas와 같은 서체 분류·굵기 계약을 소비한다. 원 바탕 face가
    // 없다는 이유로 고딕을 우선하거나 굵은 본문에 ExtraLight를 고르지 않는다.
    // 공통 정책의 정적 CSS 이름만 해제하며 사용자 요청 이름은 아래에서 보존한다.
    let fallback =
        generic_fallback_for_weight(requested_members.first().copied().unwrap_or(""), bold);
    for family in fallback
        .split(',')
        .map(|name| name.trim().trim_matches('\''))
    {
        if !families.iter().any(|candidate| candidate == family) {
            families.push(family.to_string());
        }
    }
    families
}

pub(super) fn declared_family_candidates(requested: &str) -> Vec<String> {
    let mut families = Vec::new();
    // CSS 체인을 하나의 family 이름으로 조회하면 설치된 첫 face도 놓친다.
    // SVG/Canvas와 같은 원본 순서·설치 별칭·굵기 접미사 해소를 소비한다.
    let requested_members = internal_font_family_members(requested);
    for requested_family in &requested_members {
        let requested_family = *requested_family;
        if !families.iter().any(|family| family == requested_family) {
            families.push(requested_family.to_string());
        }
        for alias in installed_render_font_aliases(requested_family) {
            if !families.iter().any(|family| family == alias) {
                families.push((*alias).to_string());
            }
        }
        if let Some(base) = base_family_without_weight_suffix(requested_family) {
            if !families.iter().any(|family| family == &base) {
                families.push(base);
            }
        }
        // 고정 advance 여부와 무관하게 같은 원 face의 설치 별칭을 먼저 찾는다.
        // paint와 renderer snapshot 진단이 이 후보 순서를 함께 소비한다.
        for alias in crate::renderer::installed_render_font_aliases(requested) {
            if !families.iter().any(|family| family == alias) {
                families.push((*alias).to_string());
            }
        }
    }
    families
}

/// 명시적 TTF 슬롯은 같은 family의 CFF보다 OS가 선택한 TTF를 먼저 쓴다.
pub(super) fn text_typeface_candidates_for_source(
    font_mgr: &FontMgr,
    system_families: &SystemFontFamilies,
    custom_typefaces: &TypefaceCatalog,
    bundled_typefaces: &TypefaceCatalog,
    requested: &str,
    style: FontStyle,
    source_ttf: bool,
) -> (Vec<String>, Vec<TypefaceCandidate>) {
    let families = text_family_candidates_for_weight(requested, *style.weight() >= 600);
    let chain = typeface_candidates_for_families_for_source(
        font_mgr,
        system_families,
        custom_typefaces,
        bundled_typefaces,
        &families,
        &declared_family_candidates(requested),
        style,
        source_ttf,
    );
    (families, chain)
}

/// 후보 목록의 구성 규칙이다. family와 스타일이 같아도 종류가 다르면 목록이 다르다.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum CandidateRequest {
    /// 고정 전진과 명시 공급이 모두 없으면 family를 직접 지정한 요청과 같다.
    Text {
        fixed_advances: bool,
        explicit_advances: bool,
        source_ttf: bool,
    },
    /// 한글이 있으면 본문 대체보다 앞에 명조 대체 family를 더한다.
    Equation { has_cjk: bool },
    /// 원 수식 family의 프로그램만 담고 생성된 대체는 뺀다.
    EquationSource,
}

// 조회 중에는 글꼴명을 빌리고 캐시에 넣을 때만 소유한다.
#[derive(PartialEq, Eq, Hash)]
struct CandidateKey<'a> {
    request: CandidateRequest,
    family: std::borrow::Cow<'a, str>,
    style: FontStyleCacheKey,
}

/// renderer 하나가 만든 후보 목록과, 목록에 없는 글자의 대체 face다.
/// 목록 안의 글리프 보유 판정과 폴백 관측은 호출자가 글자마다 한다.
/// 목록은 `MAX_SYSTEM_LOOKUPS`개, 대체 face는 `MAX_CHARACTER_DECISIONS`개까지 담는다.
/// 가득 찬 표는 비우고 다시 채운다.
/// 공급 글꼴을 바꾸는 builder는 `clear_caches()`로 비운다. 다른 이유로 비워도
/// 같은 결과를 다시 만든다. 실행 중 OS에 설치한 글꼴은 비우기 전까지 보이지 않는다.
#[derive(Default)]
pub(super) struct FontSelectionCache {
    chains: RefCell<HashMap<CandidateKey<'static>, Rc<Vec<TypefaceCandidate>>>>,
    characters: RefCell<HashMap<(char, FontStyleCacheKey), Option<TypefaceCandidate>>>,
}

impl FontSelectionCache {
    pub(super) fn for_style(
        &self,
        style: &crate::renderer::TextStyle,
        font_style: FontStyle,
        build: impl FnOnce() -> Vec<TypefaceCandidate>,
    ) -> Rc<Vec<TypefaceCandidate>> {
        let request = CandidateRequest::Text {
            fixed_advances: style.fixed_glyph_advances,
            explicit_advances: style.glyph_fallback_advance_explicit,
            source_ttf: style.source_font_is_ttf,
        };
        self.candidates(request, &style.font_family, font_style, build)
    }

    pub(super) fn candidates(
        &self,
        request: CandidateRequest,
        family: &str,
        font_style: FontStyle,
        build: impl FnOnce() -> Vec<TypefaceCandidate>,
    ) -> Rc<Vec<TypefaceCandidate>> {
        if family.len() > MAX_CACHED_FAMILY_BYTES {
            return Rc::new(build());
        }
        let key = CandidateKey {
            request,
            family: std::borrow::Cow::Borrowed(family),
            style: FontStyleCacheKey::new(font_style),
        };
        if let Some(chain) = self.chains.borrow().get(&key) {
            return chain.clone();
        }
        let chain = Rc::new(build());
        if chain.len() <= MAX_CACHED_CANDIDATES {
            let owned = CandidateKey {
                family: std::borrow::Cow::Owned(family.to_owned()),
                ..key
            };
            insert_bounded(&self.chains, MAX_SYSTEM_LOOKUPS, owned, chain.clone());
        }
        chain
    }

    /// 찾지 못한 결과도 보존하여 같은 글자의 플랫폼 조회를 반복하지 않는다.
    fn character_fallback(
        &self,
        character: char,
        style: FontStyle,
        find: impl FnOnce() -> Option<TypefaceCandidate>,
    ) -> Option<TypefaceCandidate> {
        let key = (character, FontStyleCacheKey::new(style));
        if let Some(found) = self.characters.borrow().get(&key) {
            return found.clone();
        }
        let found = find();
        insert_bounded(
            &self.characters,
            MAX_CHARACTER_DECISIONS,
            key,
            found.clone(),
        );
        found
    }

    pub(super) fn clear(&self) {
        self.chains.borrow_mut().clear();
        self.characters.borrow_mut().clear();
    }
}

/// 명시적 glyph 공급 여부까지 실제 style에서 읽어 paint와 관측을 일치시킨다.
pub(super) fn text_typeface_candidates_for_style(
    font_mgr: &FontMgr,
    system_families: &SystemFontFamilies,
    custom_typefaces: &TypefaceCatalog,
    bundled_typefaces: &TypefaceCatalog,
    style: &crate::renderer::TextStyle,
) -> (Vec<String>, Vec<TypefaceCandidate>) {
    let requested = crate::renderer::native_font_family_for_style(style);
    let font_style = font_style_for_text(style);
    let families = text_family_candidates_for_selection(
        &requested,
        *font_style.weight() >= 600,
        style.glyph_fallback_advance_explicit,
    );
    let chain = typeface_candidates_for_families_for_source(
        font_mgr,
        system_families,
        custom_typefaces,
        bundled_typefaces,
        &families,
        &declared_family_candidates(&requested),
        font_style,
        style.source_font_is_ttf,
    );
    (families, chain)
}

/// 본문과 수식이 같은 글꼴 계열 순서와 공급 경로로 후보를 조회한다.
pub(super) fn typeface_candidates_for_families(
    font_mgr: &FontMgr,
    system_families: &SystemFontFamilies,
    custom_typefaces: &TypefaceCatalog,
    bundled_typefaces: &TypefaceCatalog,
    families: &[String],
    postscript_requests: &[String],
    style: FontStyle,
) -> Vec<TypefaceCandidate> {
    typeface_candidates_for_families_for_source(
        font_mgr,
        system_families,
        custom_typefaces,
        bundled_typefaces,
        families,
        postscript_requests,
        style,
        false,
    )
}

fn typeface_candidates_for_families_for_source(
    font_mgr: &FontMgr,
    system_families: &SystemFontFamilies,
    custom_typefaces: &TypefaceCatalog,
    bundled_typefaces: &TypefaceCatalog,
    families: &[String],
    postscript_requests: &[String],
    style: FontStyle,
    source_ttf: bool,
) -> Vec<TypefaceCandidate> {
    crate::diagnostics::perf_counters::record_skia_typeface_chain_build();
    // CSS 목록의 generic처럼 플랫폼 기본 글꼴을 공통 그림 문자 family보다 먼저 쓴다.
    // 문서가 직접 요청한 그림 문자 family는 요청한 순서에 남긴다.
    let pictographs = families
        .iter()
        .rposition(|family| {
            postscript_requests.contains(family)
                || !crate::renderer::font_fallback::pictograph_fallback_families()
                    .any(|pictograph| pictograph == family)
        })
        .map_or(0, |last_text| last_text + 1);
    let mut chain = Vec::new();
    let mut companions = Vec::new();
    let mut seen = HashSet::new();
    let mut push =
        |typeface: Typeface, source: &'static str, family_order: usize, coverage_only: bool| {
            if is_placeholder_typeface(&typeface) {
                return;
            }
            let key = typeface.unique_id();
            if seen.insert(key) {
                let candidates = if coverage_only {
                    &mut companions
                } else {
                    &mut chain
                };
                candidates.push(TypefaceCandidate {
                    typeface,
                    source,
                    declared: families
                        .get(family_order)
                        .is_some_and(|family| postscript_requests.contains(family)),
                    pictograph: (pictographs..families.len()).contains(&family_order),
                    family_order,
                });
            }
        };
    for (family_order, family) in families.iter().enumerate() {
        let mut custom = custom_typefaces.glyph_candidates(family, style).peekable();
        let has_custom = custom.peek().is_some();
        for (face, coverage_only) in custom {
            push(face, "custom", family_order, coverage_only);
        }
        // 원 face의 system 프로그램보다 뒤 face의 custom 프로그램을 먼저
        // 고르면 선언 순서를 뒤집는다. 공급 출처는 각 face 내부에서 우선한다.
        // 생성 fallback은 family 요청이다. 원본/설치 별칭의 명시 ID 6만
        // 별도 프로그램으로 해석하며 같은 family의 문자 fallback은 유지한다.
        let installed = system_families.installed_family_name(family);
        // Only fold installed family spellings. PostScript names are exact identifiers.
        let system_name = installed.unwrap_or(family);
        if let Some(typeface) = (installed.is_some() || postscript_requests.contains(family))
            .then(|| match_system_family_style(font_mgr, system_families, system_name, style))
            .flatten()
        {
            if let Some(family) = installed {
                if source_ttf {
                    // 명시 TTF에서는 먼저 OS 원래 선택을 확인하고, 그것이 CFF이면
                    // 같은 스타일의 설치 TTF를 찾는다. 없는 경우 기존 사다리를 유지한다.
                    if let Some(ttf) = system_families.preferred_truetype(font_mgr, family, style) {
                        push(ttf, "system", family_order, false);
                    }
                }
                // 같은 family와 스타일이라도 한글·영문 OTF와 TTF가 서로 다른
                // 글리프를 담을 수 있다. 원 family의 모든 프로그램을 먼저 찾고, 없는
                // 글리프는 같은 family의 다른 프로그램을 대체 family보다 앞에 둔다.
                // fontconfig의 합성 Bold·Oblique는 매칭 결과의 스타일만 바꾼다.
                // 실제 Regular 프로그램을 기준으로 같은 family의 분리된
                // 글리프 공급자를 찾고, paint에서 요청한 굵기를 적용한다.
                // 같은 형식·스타일 사이에서는 OS가 고른 프로그램을 먼저 보존한다.
                // 추가 열거는 그 프로그램에 없는 글리프를 공급하는 사다리다.
                push(typeface.clone(), "system", family_order, false);
                let physical = super::synthetic_typeface::unobliqued_typeface(font_mgr, &typeface)
                    .unwrap_or_else(|| typeface.clone());
                let program_style =
                    super::synthetic_typeface::unemboldened_typeface(font_mgr, &physical)
                        .map_or_else(|| physical.font_style(), |face| face.font_style());
                for candidate in matching_system_programs(font_mgr, family, program_style) {
                    push(candidate, "system", family_order, false);
                }
            }
            push(typeface, "system", family_order, false);
        }
        let mut bundled = bundled_typefaces.glyph_candidates(family, style).peekable();
        if family.eq_ignore_ascii_case(MAPPED_SYMBOL_FONT)
            && !has_custom
            && installed.is_none()
            && bundled.peek().is_none()
        {
            // 매핑된 표시 기호는 실행 위치에 관계없이 Noto 기호 프로그램을 쓴다.
            static PACKAGED: OnceLock<Option<Typeface>> = OnceLock::new();
            if let Some(typeface) = PACKAGED.get_or_init(|| {
                FontMgr::default().new_from_bytes(
                    include_bytes!("../../../assets/fonts/NotoSansSymbols2-Regular.ttf"),
                    None,
                )
            }) {
                push(typeface.clone(), "bundled", family_order, false);
            }
        }
        for (face, coverage_only) in bundled {
            push(face, "bundled", family_order, coverage_only);
        }
    }
    if let Some(typeface) = legacy_typeface_for_style(font_mgr, style) {
        push(typeface, "legacy", families.len(), false);
    }
    chain.sort_by_key(|candidate| {
        (
            candidate.pictograph,
            candidate.family_order,
            super::font_catalog::supplied_style_rank(
                style,
                custom_typefaces
                    .program_style(&candidate.typeface)
                    .or_else(|| bundled_typefaces.program_style(&candidate.typeface))
                    .unwrap_or_else(|| candidate.typeface.font_style()),
            ),
            custom_typefaces
                .program_order(&candidate.typeface)
                .or_else(|| bundled_typefaces.program_order(&candidate.typeface))
                .unwrap_or_else(|| typeface_program_order(&candidate.typeface)),
        )
    });
    // Preserve the ordinary style/program ranking. A later supplied path
    // extends its own family after the owner's faces and before lower sources.
    for companion in companions {
        let position = chain
            .iter()
            .rposition(|owner| {
                owner.family_order == companion.family_order && owner.source == companion.source
            })
            .map_or_else(
                || {
                    chain.partition_point(|face| {
                        (face.pictograph, face.family_order)
                            <= (companion.pictograph, companion.family_order)
                    })
                },
                |last_owner| last_owner + 1,
            );
        chain.insert(position, companion);
    }
    chain
}

pub(super) fn select_typeface_for_character<'a>(
    chain: &'a [TypefaceCandidate],
    character: char,
) -> Option<&'a TypefaceCandidate> {
    if crate::renderer::text_glyph_visibility::is_nonprinting_character(character) {
        return chain
            .iter()
            .find(|candidate| !is_placeholder_typeface(&candidate.typeface));
    }
    crate::renderer::text_glyph_visibility::has_default_emoji_presentation(character)
        .then(|| select_emoji_typeface(chain, character))
        .flatten()
        .or_else(|| {
            chain
                .iter()
                .find(|candidate| covers_character(candidate, character))
        })
}

fn covers_character(candidate: &TypefaceCandidate, character: char) -> bool {
    !is_placeholder_typeface(&candidate.typeface)
        && candidate.typeface.unichar_to_glyph(character as i32) != 0
        && !has_empty_symbol_glyph(&candidate.typeface, character)
}

/// 그림 표시가 기본인 문자는 목록에 공급한 face를 플랫폼 기본 글꼴보다 먼저 쓴다.
/// 기본 글꼴의 단색 글리프가 뒤에 둔 그림 문자 family를 가리지 않게 한다.
fn select_emoji_typeface(
    chain: &[TypefaceCandidate],
    character: char,
) -> Option<&TypefaceCandidate> {
    chain
        .iter()
        .find(|candidate| candidate.source != "legacy" && covers_character(candidate, character))
}

/// Keep the declared/supplied ladder first, then ask the platform for a real
/// glyph rather than dropping text when a subset does not contain it. The
/// Korean language preference matches the existing generic CJK ladder.
pub(super) fn resolve_typeface_for_character<'a>(
    chain: &'a [TypefaceCandidate],
    character: char,
    font_mgr: &FontMgr,
    style: FontStyle,
    custom: &TypefaceCatalog,
    bundled: &TypefaceCatalog,
    cache: &FontSelectionCache,
) -> Option<std::borrow::Cow<'a, TypefaceCandidate>> {
    if let Some(candidate) = select_typeface_for_character(chain, character) {
        // 후보의 `legacy`는 기본 글꼴 자리라는 뜻이다. 그 자리를 시스템 조회로 채웠으면
        // 관측에는 실제 공급 출처를 알린다.
        if candidate.source == "legacy" {
            if let Some((_, source @ "system")) = platform_default_typeface(font_mgr, style) {
                return Some(std::borrow::Cow::Owned(TypefaceCandidate {
                    source,
                    ..candidate.clone()
                }));
            }
        }
        return Some(std::borrow::Cow::Borrowed(candidate));
    }
    // Private-use glyphs require the declared program's meaning. An unrelated
    // installed font cannot establish that meaning by sharing its codepoint.
    if crate::renderer::text_glyph_visibility::is_nonprinting_character(character)
        || character.general_category() == GeneralCategory::PrivateUse
    {
        return None;
    }
    cache
        .character_fallback(character, style, || {
            fallback_for_character(character, font_mgr, style, custom, bundled)
        })
        .map(std::borrow::Cow::Owned)
}

fn fallback_for_character(
    character: char,
    font_mgr: &FontMgr,
    style: FontStyle,
    custom: &TypefaceCatalog,
    bundled: &TypefaceCatalog,
) -> Option<TypefaceCandidate> {
    crate::diagnostics::perf_counters::record_skia_character_fallback_query();
    let covered = |face, source| {
        let candidate = TypefaceCandidate {
            typeface: face,
            source,
            declared: false,
            pictograph: false,
            family_order: usize::MAX,
        };
        select_typeface_for_character(std::slice::from_ref(&candidate), character)
            .is_some()
            .then_some(candidate)
    };
    if let Some(candidate) = font_mgr
        .match_family_style_character("", style, &["ko"], character as i32)
        .and_then(|face| covered(face, "system"))
    {
        return Some(candidate);
    }

    // Fontconfig/CoreText cannot see private fonts passed to Native Skia.
    // A GulimChe run can exhaust its monospace and platform candidates even
    // though the supplied Korean text fallback covers the missing syllable.
    if !matches!(character, '가'..='힣') {
        return None;
    }
    let families = generic_fallback_for_weight("", *style.weight() >= 600);
    for (catalog, source) in [(custom, "custom"), (bundled, "bundled")] {
        if let Some(candidate) = catalog
            .candidates(&families, style)
            .into_iter()
            .find_map(|face| covered(face, source))
        {
            return Some(candidate);
        }
    }
    None
}

fn has_empty_symbol_glyph(typeface: &Typeface, character: char) -> bool {
    if !crate::renderer::font_symbol_coverage::is_visible_symbol(character) {
        return false;
    }
    EMPTY_SYMBOL_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let empty = cache.entry(typeface.unique_id()).or_insert_with(|| {
            // DWrite는 읽을 수 있는 SFNT를 직접 메모리 stream으로 제공하지
            // 않을 수 있다. 공통 추출 경로의 table 복구까지 사용해야 빈 기호
            // 글리프가 다음 실제 공급자를 가리는 일이 없다.
            super::font_program::typeface_program_bytes(typeface).map_or_else(
                Default::default,
                |(data, index)| {
                    crate::renderer::font_symbol_coverage::empty_symbol_codepoints(&data, index)
                },
            )
        });
        empty.contains(&(character as u32))
    })
}

/// CoreText는 요청한 family 이름을 유지한 채 LastResort를 반환할 수 있다.
/// 그 프로그램의 비영 gid는 문자 대신 Unicode 블록 대용 기호이므로,
/// family_name이나 unichar_to_glyph만으로 실제 문자 공급이라고 판단하지 않는다.
fn is_placeholder_typeface(typeface: &Typeface) -> bool {
    let id = typeface.unique_id();
    PLACEHOLDER_TYPEFACE_CACHE.with(|cache| {
        if let Some(value) = cache.borrow().get(&id).copied() {
            return value;
        }
        let reserved = |name: &str| matches!(name, ".LastResort" | "LastResort");
        let placeholder = reserved(&typeface.family_name())
            || typeface
                .copy_table_data(u32::from_be_bytes(*b"name"))
                .is_some_and(|data| {
                    ttf_parser::name::Table::parse(data.as_bytes()).is_some_and(|table| {
                        table.names.into_iter().any(|name| {
                            matches!(name.name_id, 1 | 4 | 6 | 16)
                                && name.to_string().is_some_and(|value| reserved(&value))
                        })
                    })
                });
        cache.borrow_mut().insert(id, placeholder);
        placeholder
    })
}

/// OS 조회가 실제 프로그램을 공급하지 못할 때 같은 설치 family를 파일로 찾는다.
/// 정상 OS 스타일 매칭은 유지하며, family당 regular 한 개로 덮어쓰지 않는다.
fn recover_installed_system_typeface(
    font_mgr: &FontMgr,
    family: &str,
    style: FontStyle,
) -> Option<Typeface> {
    with_system_programs(|programs| {
        query_database_typeface(&programs.database, font_mgr, family, style)
    })
}

/// 설치 파일의 이름 목록. fontdb는 face마다 ID 6 레코드 하나만 남기므로 같은 파일의
/// 다른 이름은 fontdb가 남긴 이름과 짝지어 따로 둔다.
#[derive(Default)]
struct SystemPrograms {
    database: usvg::fontdb::Database,
    /// 플랫폼별로 다르게 적힌 ID 6의 나머지 이름.
    other_postscript_names: Vec<(String, String)>,
    /// 가변 글꼴 인스턴스의 PostScript 이름이 시작하는 접두사(ID 25).
    variation_prefixes: Vec<(String, String)>,
}

impl SystemPrograms {
    fn load() -> Self {
        let mut database = usvg::fontdb::Database::new();
        for directory in crate::renderer::font_paths::system_font_dirs() {
            if directory.exists() {
                database.load_fonts_dir(directory);
            }
        }
        let (mut other_postscript_names, mut variation_prefixes) = (Vec::new(), Vec::new());
        crate::renderer::font_paths::retain_fontdb_family_aliases_with(
            &mut database,
            |info, face| {
                for record in face.names() {
                    let names = match record.name_id {
                        ttf_parser::name_id::POST_SCRIPT_NAME => &mut other_postscript_names,
                        ttf_parser::name_id::VARIATIONS_POST_SCRIPT_NAME_PREFIX => {
                            &mut variation_prefixes
                        }
                        _ => continue,
                    };
                    if let Some(name) = record.to_string().filter(|name| !name.is_empty()) {
                        names.push((name, info.post_script_name.clone()));
                    }
                }
            },
        );
        other_postscript_names.retain(|(other, kept)| other != kept);
        Self {
            database,
            other_postscript_names,
            variation_prefixes,
        }
    }

    fn families(&self, selected: impl Fn(&usvg::fontdb::FaceInfo) -> bool) -> HashSet<&str> {
        self.database
            .faces()
            .filter(|info| selected(info))
            .flat_map(|info| info.families.iter().map(|(name, _)| name.as_str()))
            .collect()
    }

    fn families_declaring(&self, name: &str) -> HashSet<&str> {
        self.families(|info| {
            info.post_script_name == name
                || self
                    .other_postscript_names
                    .iter()
                    .any(|(other, kept)| other == name && *kept == info.post_script_name)
        })
    }

    fn families_prefixing(&self, name: &str) -> HashSet<&str> {
        self.families(|info| {
            info.families
                .iter()
                .any(|(family, _)| starts_with_family(name, family))
                || self.variation_prefixes.iter().any(|(prefix, kept)| {
                    name.starts_with(prefix.as_str()) && *kept == info.post_script_name
                })
        })
    }
}

fn with_system_programs<T>(read: impl FnOnce(&SystemPrograms) -> T) -> T {
    SYSTEM_PROGRAMS.with(|programs| {
        let mut programs = programs.borrow_mut();
        read(programs.get_or_insert_with(SystemPrograms::load))
    })
}

/// custom·bundled·설치 프로그램 복구가 같은 CSS 스타일 선택을 사용한다.
fn query_database_typeface(
    database: &usvg::fontdb::Database,
    font_mgr: &FontMgr,
    family: &str,
    style: FontStyle,
) -> Option<Typeface> {
    use usvg::fontdb::{Family, Query, Stretch, Style, Weight};
    let families = [Family::Name(family)];
    let stretch = match *style.width() {
        1 => Stretch::UltraCondensed,
        2 => Stretch::ExtraCondensed,
        3 => Stretch::Condensed,
        4 => Stretch::SemiCondensed,
        6 => Stretch::SemiExpanded,
        7 => Stretch::Expanded,
        8 => Stretch::ExtraExpanded,
        9 => Stretch::UltraExpanded,
        _ => Stretch::Normal,
    };
    let font_style = match style.slant() {
        skia_safe::font_style::Slant::Italic => Style::Italic,
        skia_safe::font_style::Slant::Oblique => Style::Oblique,
        _ => Style::Normal,
    };
    let id = database.query(&Query {
        families: &families,
        weight: Weight((*style.weight()).clamp(1, 1000) as u16),
        stretch,
        style: font_style,
    })?;
    // 설치 파일은 매핑한 채로 연다. 파일이 없는 메모리 글꼴만 사본을 소유한다.
    let mapped = match database.face_source(id)? {
        (usvg::fontdb::Source::File(path), index) => {
            skia_safe::Data::from_filename(path).map(|data| (data, index))
        }
        _ => None,
    };
    match mapped {
        Some((data, index)) => super::font_catalog::typeface_from_snapshot(font_mgr, &data, index),
        None => database
            .with_face_data(id, |bytes, index| {
                super::font_catalog::typeface_from_data(font_mgr, bytes, index)
            })
            .flatten(),
    }
    .filter(|typeface| !is_placeholder_typeface(typeface))
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct FontStyleCacheKey {
    weight: i32,
    width: i32,
    slant: i32,
}

impl FontStyleCacheKey {
    fn new(style: FontStyle) -> Self {
        Self {
            weight: *style.weight(),
            width: *style.width(),
            slant: style.slant() as i32,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct FontLookupKey {
    family: String,
    style: FontStyleCacheKey,
}

// Each lookup cache retains at most 64 KiB of family-name payload.
const MAX_SYSTEM_LOOKUPS: usize = 256;
const MAX_CACHED_FAMILY_BYTES: usize = 256;
/// 목록 하나가 붙드는 face 수의 상한. 넘는 목록은 만들어 쓰고 보관하지 않는다.
const MAX_CACHED_CANDIDATES: usize = 64;
/// 글자마다 남기는 결과의 상한. 한글 한 쪽에는 family 조회 상한보다 많은 음절이 나온다.
pub(super) const MAX_CHARACTER_DECISIONS: usize = 4096;

fn insert_bounded<K: Eq + std::hash::Hash, V>(
    cache: &RefCell<HashMap<K, V>>,
    limit: usize,
    key: K,
    value: V,
) {
    let mut entries = cache.borrow_mut();
    if entries.len() >= limit {
        entries.clear();
    }
    entries.insert(key, value);
}

fn remember_system_lookup<T: Clone>(
    cache: &RefCell<HashMap<FontLookupKey, T>>,
    key: FontLookupKey,
    value: &T,
) {
    if key.family.len() > MAX_CACHED_FAMILY_BYTES {
        return;
    }
    insert_bounded(cache, MAX_SYSTEM_LOOKUPS, key, value.clone());
}

/// 글꼴과 그 공급 출처다.
type SuppliedTypeface = (Typeface, &'static str);

thread_local! {
    static EMPTY_SYMBOL_CACHE: RefCell<HashMap<u32, std::collections::BTreeSet<u32>>> =
        RefCell::new(HashMap::new());
    static PLACEHOLDER_TYPEFACE_CACHE: RefCell<HashMap<u32, bool>> =
        RefCell::new(HashMap::new());
    static SYSTEM_PROGRAMS: RefCell<Option<SystemPrograms>> = const { RefCell::new(None) };
    static SYSTEM_PROGRAM_ORDER: RefCell<HashMap<u32, u8>> =
        RefCell::new(HashMap::new());
    static SYSTEM_TYPEFACE_CACHE: RefCell<HashMap<FontLookupKey, Option<Typeface>>> =
        RefCell::new(HashMap::new());
    static SYSTEM_PROGRAM_CANDIDATES: RefCell<HashMap<FontLookupKey, Vec<Typeface>>> =
        RefCell::new(HashMap::new());
    static LEGACY_TYPEFACE_CACHE: RefCell<HashMap<FontStyleCacheKey, Option<SuppliedTypeface>>> =
        RefCell::new(HashMap::new());
}

fn typeface_is_cff(typeface: &Typeface) -> bool {
    if let Some((data, index)) = typeface.to_existing_font_data() {
        return crate::renderer::native_pua_fonts::is_cff_program(data.as_bytes(), index);
    }
    typeface.to_font_bytes().is_some_and(|(bytes, index)| {
        crate::renderer::native_pua_fonts::is_cff_program(&bytes, index)
    })
}

fn typeface_is_truetype(typeface: &Typeface) -> bool {
    let has_glyf = |bytes: &[u8], index| {
        ttf_parser::Face::parse(bytes, index).is_ok_and(|face| face.tables().glyf.is_some())
    };
    if let Some((data, index)) = typeface.to_existing_font_data() {
        return has_glyf(data.as_bytes(), index);
    }
    typeface
        .to_font_bytes()
        .is_some_and(|(bytes, index)| has_glyf(&bytes, index))
}

const MAX_PROGRAM_ORDER_ENTRIES: usize = 256;

/// 파일 확장자 대신 실제 SFNT/collection의 선택 face를 확인한다.
fn typeface_program_order(face: &Typeface) -> u8 {
    SYSTEM_PROGRAM_ORDER.with(|cache| {
        if let Some(order) = cache.borrow().get(&face.unique_id()).copied() {
            return order;
        }
        let order = if let Some(order) = super::font_program::original_program_order(face) {
            order
        } else {
            // Table reconstruction loses the original container. Only the exact
            // installed program may restore that information; family names and
            // file extensions are insufficient.
            let installed = face.post_script_name().and_then(|name| {
                with_system_programs(|SystemPrograms { database, .. }| {
                    database
                        .faces()
                        .filter(|info| info.post_script_name == name)
                        .filter_map(|info| {
                            database
                                .with_face_data(info.id, |bytes, index| {
                                    super::font_program::same_program_tables(face, bytes, index)
                                        .then(|| super::font_program::program_order(bytes, index))
                                })
                                .flatten()
                        })
                        .min()
                })
            });
            installed.unwrap_or_else(|| if typeface_is_cff(face) { 2 } else { 3 })
        };
        let mut entries = cache.borrow_mut();
        if entries.len() >= MAX_PROGRAM_ORDER_ENTRIES {
            entries.clear();
        }
        entries.insert(face.unique_id(), order);
        order
    })
}

fn matching_system_programs(font_mgr: &FontMgr, family: &str, style: FontStyle) -> Vec<Typeface> {
    let key = FontLookupKey {
        family: family.to_owned(),
        style: FontStyleCacheKey::new(style),
    };
    SYSTEM_PROGRAM_CANDIDATES.with(|cache| {
        if let Some(found) = cache.borrow().get(&key) {
            return found.clone();
        }
        let mut set = font_mgr.match_family(family);
        let mut found: Vec<_> = (0..set.count())
            .filter_map(|index| {
                if FontStyleCacheKey::new(set.style(index).0) != key.style {
                    return None;
                }
                let candidate = set.new_typeface(index)?;
                // Fontconfig의 스타일 목록에는 pattern 대체 계열도 섞인다.
                // 목록의 요청 이름을 실제 프로그램의 family 선언으로 간주하지 않는다.
                if !typeface_declares_family(&candidate, family) {
                    return None;
                }
                Some(candidate)
            })
            .collect();
        // 같은 family의 TTF → TTC face → OTF를 모두 다른 family보다 앞에 둔다.
        found.sort_by_key(typeface_program_order);
        remember_system_lookup(cache, key, &found);
        found
    })
}

pub(super) fn collect_system_families(font_mgr: &FontMgr) -> SystemFontFamilies {
    // Only the default manager calls this function. Share its installed-name
    // snapshot, keeping host-provided fonts and mutable matches renderer-local.
    static NAMES: OnceLock<Arc<HashSet<String>>> = OnceLock::new();
    let names = NAMES.get_or_init(|| {
        crate::diagnostics::perf_counters::record_skia_family_enumeration();
        Arc::new(font_mgr.family_names().collect())
    });
    SystemFontFamilies {
        names: Arc::clone(names),
        ..Default::default()
    }
}

pub(super) fn has_system_family(system_families: &SystemFontFamilies, family: &str) -> bool {
    // Skia의 실제 family 조회는 ASCII 대소문자를 구분하지 않는다.
    // 설치 이름 HyhwpEQ를 요청 HYhwpEQ의 사전 필터에서 제외하면
    // 측정 face 대신 대체 글꼴로 표시하게 된다. 없는 이름은 계속 제외한다.
    system_families.installed_family_name(family).is_some()
}

pub(super) fn match_system_family_style(
    font_mgr: &FontMgr,
    system_families: &SystemFontFamilies,
    family: &str,
    style: FontStyle,
) -> Option<Typeface> {
    let key = FontLookupKey {
        family: family.to_string(),
        style: FontStyleCacheKey::new(style),
    };
    SYSTEM_TYPEFACE_CACHE.with(|cache| {
        if let Some(cached) = { cache.borrow().get(&key).cloned() } {
            return cached;
        }

        let system_family = has_system_family(system_families, family);
        let matched = (if system_family {
            font_mgr.match_family_style(family, style)
        } else {
            // 설치된 style set의 name ID 6만 조회한다. 없는 이름을 OS에
            // 질의하면 headless CoreText의 다운로드 IPC를 유발할 수 있다.
            system_families.postscript_face(font_mgr, family)
        })
        .filter(|typeface| !is_placeholder_typeface(typeface))
        .or_else(|| recover_installed_system_typeface(font_mgr, family, style));
        // 같은 family와 같은 스타일의 설치본이 여러 형식이면 TrueType을 먼저
        // 표시한다. PostScript 지정과 서로 다른 스타일은 바꾸지 않는다.
        let matched = if system_family {
            matched.map(|original| {
                let original_style = FontStyleCacheKey::new(original.font_style());
                let mut set = font_mgr.match_family(family);
                let original_order = typeface_program_order(&original);
                let selected = (0..set.count())
                    .filter_map(|index| {
                        let (candidate_style, _) = set.style(index);
                        if FontStyleCacheKey::new(candidate_style) != original_style {
                            return None;
                        }
                        let candidate = set.new_typeface(index)?;
                        // 형식 우선순위만 바꾼다. 같은 형식의 다른 버전으로
                        // OS의 프로그램 선택을 다시 덮어쓰지 않는다.
                        (typeface_declares_family(&candidate, family)
                            && typeface_program_order(&candidate) < original_order)
                            .then_some(candidate)
                    })
                    .min_by_key(typeface_program_order);
                selected.unwrap_or(original)
            })
        } else {
            matched
        };
        remember_system_lookup(cache, key, &matched);
        matched
    })
}

pub(super) fn legacy_typeface_for_style(font_mgr: &FontMgr, style: FontStyle) -> Option<Typeface> {
    platform_default_typeface(font_mgr, style).map(|(typeface, _)| typeface)
}

/// 플랫폼 기본 글꼴과 그 공급 출처다. fontconfig 설정이 기본 family를 정하지 않으면 Skia의 기본
/// 조회가 빈다. 그때는 숫자를 가진 글꼴을 시스템에 물어 그 자리에 둔다. 비워 두면 뒤의 그림 문자
/// family가 본문·수식의 숫자를 그린다.
fn platform_default_typeface(font_mgr: &FontMgr, style: FontStyle) -> Option<SuppliedTypeface> {
    let key = FontStyleCacheKey::new(style);
    LEGACY_TYPEFACE_CACHE.with(|cache| {
        if let Some(cached) = { cache.borrow().get(&key).cloned() } {
            return cached;
        }

        let matched = font_mgr
            .legacy_make_typeface(None::<&str>, style)
            .map(|typeface| (typeface, "legacy"))
            .or_else(|| {
                font_mgr
                    .match_family_style_character("", style, &["ko"], '0' as i32)
                    .map(|typeface| (typeface, "system"))
            });
        cache.borrow_mut().insert(key, matched.clone());
        matched
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn missing_family_is_filtered_before_system_lookup() {
        installed_localized_family_is_not_discarded_by_primary_name_enumeration();
        program_order_cache_recomputes_evicted_faces();
        let font_mgr = FontMgr::default();
        let mut system_families = SystemFontFamilies::default();

        assert!(match_system_family_style(
            &font_mgr,
            &system_families,
            "Definitely Missing RHWP Test Font",
            FontStyle::normal(),
        )
        .is_none());
        Arc::make_mut(&mut system_families.names).insert("RHWP membership witness".into());
        for name in [
            "없는 가족",
            "Missing Family",
            "Missing/Program",
            "Font[Face]",
        ] {
            assert!(match_system_family_style(
                &font_mgr,
                &system_families,
                name,
                FontStyle::normal(),
            )
            .is_none());
        }
        let missing = |family: &str| {
            assert!(match_system_family_style(
                &font_mgr,
                &system_families,
                family,
                FontStyle::normal(),
            )
            .is_none());
        };
        let last_missing = format!("RHWP missing family {MAX_SYSTEM_LOOKUPS}");
        for index in 0..=MAX_SYSTEM_LOOKUPS {
            missing(&format!("RHWP missing family {index}"));
        }
        SYSTEM_TYPEFACE_CACHE.with(|cache| {
            assert!(cache.borrow().keys().any(|key| key.family == last_missing));
        });
        let at_limit = format!("RHWP {}", "x".repeat(MAX_CACHED_FAMILY_BYTES - 5));
        missing(&at_limit);
        let too_long = "찾".repeat(MAX_CACHED_FAMILY_BYTES / 3 + 1);
        missing(&too_long);
        SYSTEM_TYPEFACE_CACHE.with(|cache| {
            let entries = cache.borrow();
            assert!(entries.len() <= MAX_SYSTEM_LOOKUPS);
            assert!(entries.keys().any(|key| key.family == at_limit));
            assert!(entries
                .keys()
                .all(|key| key.family.len() <= MAX_CACHED_FAMILY_BYTES));
        });
        // 사양상 ID 6일 수 없는 요청은 실제 시스템 색인을 시작하지 않는다.
        assert!(system_families.postscript_faces.lock().unwrap().is_empty());

        // macOS의 LastResort는 비영(非零) gid를 반환하지만 문자의 실제
        // 글리프가 아니다. 네이티브 글꼴 공급에서 이를 coverage로 세지 않는다.
        #[cfg(target_os = "macos")]
        {
            let placeholder = font_mgr
                .match_family_style(".LastResort", FontStyle::normal())
                .expect("macOS의 내장 LastResort 프로그램");
            assert_ne!(placeholder.unichar_to_glyph('나' as i32), 0);
            let chain = [TypefaceCandidate::primary(placeholder, "system")];
            assert!(
                select_typeface_for_character(&chain, '나').is_none(),
                "블록 대용 글리프를 실제 한글 coverage로 사용하지 않음"
            );
        }
    }

    #[test]
    fn system_family_membership_matches_skia_family_lookup() {
        let mut system_families = SystemFontFamilies::default();
        Arc::make_mut(&mut system_families.names).insert("AppleGothic".to_string());

        assert!(has_system_family(&system_families, "AppleGothic"));
        assert!(has_system_family(&system_families, "applegothic"));
        assert!(has_system_family(&system_families, "APPLEGOTHIC"));
        assert!(!has_system_family(&system_families, "AppleGothic Extra"));
        assert!(!has_system_family(&system_families, "Missing Family"));
        assert_eq!(
            system_families.installed_family_name("APPLEGOTHIC"),
            Some("AppleGothic")
        );
        Arc::make_mut(&mut system_families.names).insert("Applegothic".into());
        assert_eq!(
            system_families.installed_family_name("Applegothic"),
            Some("Applegothic")
        );
        assert_eq!(
            system_families.installed_family_name("APPLEGOTHIC"),
            Some("APPLEGOTHIC")
        );
    }

    #[cfg(target_os = "linux")]
    fn program_order_cache_recomputes_evicted_faces() {
        let manager = FontMgr::default();
        let ttf =
            include_bytes!("../../../tests/fixtures/native_font_family_names/family-contract.ttf");
        let cff =
            include_bytes!("../../../assets/fonts/LatinModernMath-VariableOutline-subset.otf");
        let first = manager
            .new_from_data(skia_safe::Data::new_copy(ttf), 0)
            .unwrap();
        assert_eq!(typeface_program_order(&first), 0);
        for _ in 0..MAX_PROGRAM_ORDER_ENTRIES {
            let face = manager
                .new_from_data(skia_safe::Data::new_copy(cff), 0)
                .unwrap();
            assert_eq!(typeface_program_order(&face), 2);
        }
        SYSTEM_PROGRAM_ORDER.with(|cache| {
            let entries = cache.borrow();
            assert!(entries.len() <= MAX_PROGRAM_ORDER_ENTRIES);
            assert!(!entries.contains_key(&first.unique_id()));
        });
        assert_eq!(typeface_program_order(&first), 0);
    }

    fn installed_localized_family_is_not_discarded_by_primary_name_enumeration() {
        let font_mgr = FontMgr::default();
        let mut database = usvg::fontdb::Database::new();
        database.load_font_data(
            include_bytes!("../../../tests/fixtures/native_font_family_names/family-contract.ttf")
                .to_vec(),
        );
        let localized = "검사용 표기 가족";
        let source = query_database_typeface(&database, &font_mgr, localized, FontStyle::normal())
            .expect("SFNT 자체가 선언한 한국어 family");
        let mut enumerated = SystemFontFamilies::default();
        Arc::make_mut(&mut enumerated.names).insert(source.family_name());
        assert!(!has_system_family(&enumerated, localized));

        struct RestoreDatabase(Option<SystemPrograms>);
        impl Drop for RestoreDatabase {
            fn drop(&mut self) {
                SYSTEM_PROGRAMS.with(|programs| {
                    *programs.borrow_mut() = self.0.take();
                });
                SYSTEM_TYPEFACE_CACHE.with(|cache| cache.borrow_mut().clear());
            }
        }
        let _restore = RestoreDatabase(SYSTEM_PROGRAMS.with(|slot| {
            slot.borrow_mut().replace(SystemPrograms {
                database,
                ..Default::default()
            })
        }));
        let recovered =
            match_system_family_style(&font_mgr, &enumerated, localized, FontStyle::normal())
                .expect("OS의 대표 이름 목록에 없어도 설치 파일의 실제 family는 조회한다");
        assert_eq!(recovered.family_name(), source.family_name());
        assert_eq!(
            recovered.unichar_to_glyph('A' as i32),
            source.unichar_to_glyph('A' as i32)
        );
        let empty_catalog = TypefaceCatalog::default();
        let (_, candidates) = text_typeface_candidates_for_source(
            &font_mgr,
            &enumerated,
            &empty_catalog,
            &empty_catalog,
            localized,
            FontStyle::normal(),
            true,
        );
        assert_eq!(
            candidates
                .first()
                .map(|candidate| candidate.typeface.family_name()),
            Some(source.family_name()),
            "현지화 이름은 fallback보다 먼저 실제 설치 family로 선택한다"
        );
        assert!(match_system_family_style(
            &font_mgr,
            &enumerated,
            "RHWP Nonexistent Installed Family",
            FontStyle::normal(),
        )
        .is_none());
    }
}
