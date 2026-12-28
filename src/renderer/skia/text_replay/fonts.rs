//! 선택한 실제 face와 본문 스타일로 동일한 글자 폰트를 만든다.
use super::super::font_lookup::{
    font_style_for_text, resolve_typeface_for_character, typeface_declares_family,
    TypefaceCandidate, MAX_CHARACTER_DECISIONS,
};
use super::super::synthetic_typeface::{unemboldened_typeface, unobliqued_typeface};
use crate::renderer::{internal_font_family_members, TextStyle};
use skia_safe::{
    font, font_arguments::VariationPosition, Canvas, Font, FontArguments, FontMgr, FontStyle,
    Paint, Typeface,
};
use std::{cell::RefCell, collections::HashMap};

pub(in crate::renderer::skia) fn compatibility_glyph(font: &Font, text: &str) -> Option<char> {
    crate::renderer::pua_glyph::candidate(text)
        .into_iter()
        .chain(crate::renderer::pua_glyph::fallback_candidate(text))
        .find(|ch| {
            let glyph = font.typeface().unichar_to_glyph(*ch as i32);
            glyph != 0 && font.get_path(glyph).is_some_and(|path| !path.is_empty())
        })
}

const MAX_FACE_DECISIONS: usize = 256;
const MAX_CACHED_FAMILY_BYTES: usize = 256;

thread_local! {
    static OUTLINE_REPLAY_FACES: RefCell<HashMap<u32, bool>> = RefCell::new(HashMap::new());
    static OWN_HEAVY_FACES: RefCell<HashMap<(u32, String), bool>> = RefCell::new(HashMap::new());
    static SYSTEM_PROGRAM_FACES: RefCell<SystemProgramFaces> = RefCell::new(SystemProgramFaces::default());
    static VERIFIED_SYSTEM_GLYPHS: RefCell<HashMap<(u32, u32, char), bool>> = RefCell::new(HashMap::new());
}

// Once full, start admitting the next document's faces. These decisions own
// IDs and metadata only, so evicting them never changes the selected face.
fn remember_face_decision<K: Eq + std::hash::Hash>(
    cache: &mut HashMap<K, bool>,
    key: K,
    value: bool,
) {
    if cache.len() >= MAX_FACE_DECISIONS {
        cache.clear();
    }
    cache.insert(key, value);
}

#[derive(Default)]
struct SystemProgramFaces {
    faces: HashMap<u32, Option<SystemProgramFace>>,
    bytes: usize,
}

#[derive(Clone)]
struct SystemProgramFace {
    face: Typeface,
    static_truetype: bool,
}

/// 시스템 face의 조회 메트릭과 실제 paint가 같은 프로그램을 소비하게 한다.
/// 등록된 같은 이름의 여러 버전에서 OS face의 cmap과 그리기 프로그램이 어긋나도
/// 선택한 face가 제공하는 바이트를 다시 열면 같은 glyph 번호·윤곽을 함께 소유한다.
fn system_program_face(font_mgr: &FontMgr, original: &Typeface) -> Option<SystemProgramFace> {
    const MAX_FACES: usize = 256;
    const MAX_SOURCE_BYTES: usize = 32 * 1024 * 1024;
    const MAX_RETAINED_BYTES: usize = 64 * 1024 * 1024;
    let id = original.unique_id();
    if let Some(found) = SYSTEM_PROGRAM_FACES.with(|cache| cache.borrow().faces.get(&id).cloned()) {
        return found;
    }
    let prepared = (|| {
        let (bytes, index) = super::super::font_program::reopenable_program(original)?;
        if bytes.len() > MAX_SOURCE_BYTES {
            return None;
        }
        // 매핑한 파일은 OS가 회수할 수 있으므로 이 캐시가 소유하는 사본만 예산에 센다.
        let (data, retained) = bytes.into_data();
        let mut face = super::super::font_catalog::typeface_from_snapshot(font_mgr, &data, index)?;
        let coordinates = original.variation_design_position().unwrap_or_default();
        if !coordinates.is_empty() {
            let mut arguments =
                FontArguments::new().set_variation_design_position(VariationPosition {
                    coordinates: &coordinates,
                });
            // nonzero TTC face를 독립 SFNT로 복구한 경우의 실제 index도 보존한다.
            let physical_index = face
                .to_existing_font_data()
                .and_then(|(_, index)| usize::try_from(index).ok())
                .unwrap_or(usize::try_from(index).ok()?);
            arguments.set_collection_index(physical_index);
            face = face.clone_with_arguments(&arguments)?;
        }
        let static_truetype = index == 0
            && data.as_bytes().get(..4) != Some(b"ttcf")
            && original.font_style() == face.font_style()
            && original.read_table_tags().is_some_and(|tags| {
                tags.contains(&u32::from_be_bytes(*b"glyf"))
                    && [
                        *b"fvar", *b"COLR", *b"SVG ", *b"sbix", *b"CBLC", *b"CBDT", *b"EBLC",
                        *b"EBDT",
                    ]
                    .iter()
                    .all(|tag| !tags.contains(&u32::from_be_bytes(*tag)))
            });
        Some((
            SystemProgramFace {
                face,
                static_truetype,
            },
            retained,
        ))
    })();
    let retained = prepared.as_ref().map_or(0, |(_, bytes)| *bytes);
    let face = prepared.map(|(face, _)| face);
    SYSTEM_PROGRAM_FACES.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.faces.len() >= MAX_FACES
            || cache.bytes.saturating_add(retained) > MAX_RETAINED_BYTES
        {
            cache.faces.clear();
            cache.bytes = 0;
        }
        cache.bytes += retained;
        cache.faces.insert(id, face.clone());
    });
    face
}

/// 실제 glyph ID·무힌팅 윤곽·자연 전진이 같은 정적 TTF만 OS의 raster 설정을 유지한다.
/// CFF·TTC·가변·컬러 face와 불일치 glyph는 기존 실제 프로그램 재개방을 그대로 쓴다.
fn same_static_glyph(original: &Typeface, prepared: &Typeface, character: char) -> bool {
    let key = (original.unique_id(), prepared.unique_id(), character);
    if let Some(same) = VERIFIED_SYSTEM_GLYPHS.with(|cache| cache.borrow().get(&key).copied()) {
        return same;
    }
    let glyph = original.unichar_to_glyph(character as i32);
    let same = glyph != 0 && glyph == prepared.unichar_to_glyph(character as i32) && {
        let size = original.units_per_em().unwrap_or(0) as f32;
        let make_font = |face: &Typeface| {
            let mut font = Font::new(face.clone(), size);
            font.set_hinting(skia_safe::FontHinting::None);
            font.set_subpixel(true);
            font.set_baseline_snap(false);
            font
        };
        let a = make_font(original);
        let b = make_font(prepared);
        size > 0.0
            && a.get_path(glyph)
                .zip(b.get_path(glyph))
                .is_some_and(|(a, b)| !a.is_empty() && a == b)
            && a.measure_str(character.to_string(), None).0
                == b.measure_str(character.to_string(), None).0
    };
    VERIFIED_SYSTEM_GLYPHS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= MAX_CHARACTER_DECISIONS {
            cache.clear();
        }
        cache.insert(key, same);
    });
    same
}

fn candidate_typeface(candidate: &TypefaceCandidate, font_mgr: &FontMgr, sample: &str) -> Typeface {
    if matches!(candidate.source, "system" | "legacy") {
        if let Some(prepared) = system_program_face(font_mgr, &candidate.typeface) {
            if prepared.static_truetype
                && !sample.is_empty()
                && sample.chars().all(|character| {
                    same_static_glyph(&candidate.typeface, &prepared.face, character)
                })
            {
                return candidate.typeface.clone();
            }
            return prepared.face;
        }
    }
    candidate.typeface.clone()
}

/// 한 런의 모든 글자와 paint pass가 함께 쓰는 글꼴 요청이다.
/// 글자나 선택한 face와 무관한 판정만 담아 런마다 한 번 구한다.
pub(super) struct RunFontStyle<'a> {
    style: &'a TextStyle,
    pub(super) font_style: FontStyle,
    visually_bold: bool,
    /// 굵게를 지정하지 않은 런이 첫 family로 요청한 굵은 제목 글꼴.
    heavy_family: Option<&'a str>,
}

impl<'a> RunFontStyle<'a> {
    pub(super) fn new(style: &'a TextStyle) -> Self {
        let first_family = internal_font_family_members(&style.font_family)
            .first()
            .copied();
        Self {
            style,
            font_style: font_style_for_text(style),
            visually_bold: style.is_visually_bold(),
            heavy_family: first_family.filter(|family| {
                !style.bold && crate::renderer::style_resolver::is_heavy_display_face(family)
            }),
        }
    }
}

fn owns_intrinsic_heavy_face(typeface: &Typeface, requested: &str) -> bool {
    // 따옴표를 감싼 굵은 계열 이름은 임의로 길 수 있다. 긴 입력도 같은 방식으로 판정한다.
    let key = (requested.len() <= MAX_CACHED_FAMILY_BYTES)
        .then(|| (typeface.unique_id(), requested.to_owned()));
    if let Some(owned) = key
        .as_ref()
        .and_then(|key| OWN_HEAVY_FACES.with(|cache| cache.borrow().get(key).copied()))
    {
        return owned;
    }
    // 대체명 목록에는 fallback도 섞인다. 이름 사다리만으로 원 face라고
    // 판단하지 않고 실제 선택한 프로그램의 family 레코드를 확인한다.
    let owned = typeface_declares_family(typeface, requested);
    if let Some(key) = key {
        OWN_HEAVY_FACES.with(|cache| remember_face_decision(&mut cache.borrow_mut(), key, owned));
    }
    owned
}

pub(super) fn for_text(
    replay: &super::SkiaTextReplay<'_>,
    chain: &[TypefaceCandidate],
    sample: &str,
    size: f32,
    run: &RunFontStyle<'_>,
) -> Option<Font> {
    let style = run.style;
    let font_mgr = replay.font_mgr;
    let observer = replay.font_fallback_observer;
    if let Some(ch) = sample
        .chars()
        .find(|ch| !crate::renderer::text_glyph_visibility::is_nonprinting_character(*ch))
    {
        // 첫소리만 지원하는 글꼴에서 나머지 옛한글 자모가 낱자로 풀리지 않게
        // 모아쓰기 단위 전체를 지원하는 첫 후보를 사용한다.
        let complete = if sample.chars().nth(1).is_some()
            && crate::renderer::contains_old_hangul_jamo(sample)
        {
            chain.iter().find(|candidate| {
                sample
                    .chars()
                    .all(|c| candidate.typeface.unichar_to_glyph(c as i32) != 0)
            })
        } else {
            None
        };
        let Some(candidate) = complete.map(std::borrow::Cow::Borrowed).or_else(|| {
            resolve_typeface_for_character(
                chain,
                ch,
                font_mgr,
                run.font_style,
                replay.custom_typefaces,
                replay.bundled_typefaces,
                replay.font_selection,
            )
        }) else {
            if let Some(observer) = observer {
                observer.missing(&style.font_family);
            }
            // An absent visible glyph still occupies its composed position. Use the
            // font's own .notdef outline after exhausting real character coverage.
            // Explicit glyph fallbacks retain their declared order.
            if crate::renderer::text_glyph_visibility::visible_missing_sign(ch) {
                return chain.iter().find_map(|candidate| {
                    let face = &candidate.typeface;
                    let font = Font::new(face.clone(), size);
                    (face.unichar_to_glyph(ch as i32) == 0
                        && font.get_path(0).is_some_and(|path| !path.is_empty()))
                    .then(|| finish(face.clone(), size, run, replay))
                });
            }
            return None;
        };
        let font = finish(
            candidate_typeface(&candidate, font_mgr, sample),
            size,
            run,
            replay,
        );
        if !candidate.declared {
            if let Some(observer) = observer {
                observer.selected(
                    &style.font_family,
                    font.typeface().family_name(),
                    candidate.source,
                    style,
                );
            }
        }
        return Some(font);
    }
    if let Some(candidate) = chain.first() {
        Some(finish(
            candidate_typeface(candidate, font_mgr, sample),
            size,
            run,
            replay,
        ))
    } else {
        let mut font = Font::default();
        font.set_size(size);
        font.set_edging(font::Edging::AntiAlias);
        font.set_subpixel(true);
        preserve_geometry(&mut font, replay.geometric_text);
        Some(font)
    }
}

pub(super) fn preserve_geometry(font: &mut Font, geometric_text: bool) {
    if geometric_text {
        font.set_subpixel(true);
        font.set_hinting(skia_safe::FontHinting::None);
        font.set_baseline_snap(false);
    }
}

fn finish(
    tf: Typeface,
    size: f32,
    run: &RunFontStyle<'_>,
    replay: &super::SkiaTextReplay<'_>,
) -> Font {
    let style = run.style;
    let font_mgr = replay.font_mgr;
    let tf = if style.italic {
        unobliqued_typeface(font_mgr, &tf).unwrap_or(tf)
    } else {
        tf
    };
    // nominal과 SkShaper가 같은 일반 텍스트용 기본 윤곽 프로그램을 소비한다.
    let tf = super::monochrome::text_typeface(font_mgr, &tf).unwrap_or(tf);
    let owns_heavy = run
        .heavy_family
        .is_some_and(|family| owns_intrinsic_heavy_face(&tf, family));
    let tf = if owns_heavy {
        // source의 bold가 아닌 fallback 보완 weight다. fontconfig가 붙인
        // 가상 weight도 원 프로그램으로 되돌리며 실제 bold·기울임은 보존한다.
        unemboldened_typeface(font_mgr, &tf).unwrap_or(tf)
    } else {
        tf
    };
    let is_bold_face = *tf.font_style().weight() >= 600;
    let is_slanted_face = tf.font_style().slant() != skia_safe::font_style::Slant::Upright;
    let mut font = Font::new(
        super::super::pdf_fonts::for_output(replay.pdf_fonts, font_mgr, tf),
        size,
    );
    font.set_edging(font::Edging::AntiAlias);
    // 글줄이 정한 소수 원점을 glyph raster에서도 보존한다.
    font.set_subpixel(true);
    // 원본 폭과 기준선으로 배치한 생성 번호의 소수 원점을
    // 정수로 반올림하지 않는다. Canvas도 이 원점에서 그린다.
    if style.fixed_glyph_advances {
        font.set_baseline_snap(false);
    }
    preserve_geometry(&mut font, replay.geometric_text);
    if run.visually_bold && !is_bold_face && !owns_heavy {
        font.set_embolden(true);
    }
    // 한컴 Print의 직립 프로그램 합성은 x/y shear 1/3이다.
    // 실제 기울임 face에는 중복 shear를 적용하지 않는다.
    if style.italic && !is_slanted_face {
        font.set_skew_x(crate::renderer::text_transform::SYNTHETIC_ITALIC_SKEW as f32);
    }
    font
}

/// bitmap·색상·가변 글꼴은 별도 재생 계약이다. 단색 SFNT 윤곽만 수용한다.
fn has_monochrome_source_outline(font: &Font) -> bool {
    let face = font.typeface();
    OUTLINE_REPLAY_FACES.with(|cache| {
        let id = face.unique_id();
        if let Some(supported) = cache.borrow().get(&id) {
            return *supported;
        }
        let supported = face.read_table_tags().is_some_and(|tags| {
            let contains = |tag: &[u8; 4]| tags.contains(&u32::from_be_bytes(*tag));
            [*b"glyf", *b"CFF "].iter().any(contains)
                && ![
                    *b"EBLC", *b"EBDT", *b"CBLC", *b"CBDT", *b"bloc", *b"bdat", *b"sbix", *b"COLR",
                    *b"SVG ", *b"fvar",
                ]
                .iter()
                .any(contains)
        });
        remember_face_decision(&mut cache.borrow_mut(), id, supported);
        supported
    })
}

/// 한 글자를 PDF 문자 없이 그릴 때 쓰는 윤곽. 비트맵만 있는 glyph에는 없다.
pub(super) fn cluster_outline(font: &Font, text: &str) -> Option<skia_safe::Path> {
    let mut characters = text.chars();
    let character = characters.next().filter(|_| characters.next().is_none())?;
    let mut font = font.clone();
    font.set_hinting(skia_safe::FontHinting::None);
    font.set_baseline_snap(false);
    font.get_path(font.unichar_to_glyph(character as i32))
}

/// Print의 독립 glyph는 실제 선택한 Font의 윤곽을 기존 paint·원점에 재생한다.
/// 여러 scalar의 shaping과 path가 없는 glyph는 원래 텍스트 재생에 맡긴다.
pub(super) fn draw_positioned_cluster(
    canvas: &Canvas,
    text: &str,
    origin: (f32, f32),
    font: &Font,
    paint: &Paint,
    geometric_text: bool,
) {
    if geometric_text && has_monochrome_source_outline(font) {
        let mut characters = text.chars();
        if let Some(character) = characters.next().filter(|_| characters.next().is_none()) {
            let glyph = font.unichar_to_glyph(character as i32);
            if let Some(path) = font.get_path(glyph) {
                canvas.save();
                canvas.translate(origin);
                canvas.draw_path(&path, paint);
                canvas.restore();
                return;
            }
        }
    }
    canvas.draw_str(text, origin, font, paint);
}
