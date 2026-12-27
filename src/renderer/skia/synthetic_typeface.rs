use super::{
    cache::BoundedCache, font_program::reopenable_program, line_replay::floor_stroke_to_device,
};
use crate::renderer::font_paths::{MAX_NATIVE_CUSTOM_FONT_BYTES, MAX_NATIVE_CUSTOM_FONT_FILES};
use skia_safe::{
    font_arguments::VariationPosition, Canvas, Font, FontArguments, FontMgr, Paint, Point, Typeface,
};
use std::cell::RefCell;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum SyntheticStyle {
    Weight,
    Slant,
}

#[derive(Clone)]
enum PhysicalFace {
    Original,
    Reopened(Typeface),
}

thread_local! {
    static PHYSICAL_FACES: RefCell<BoundedCache<Option<PhysicalFace>, (u32, SyntheticStyle)>> =
        RefCell::new(BoundedCache::new(MAX_NATIVE_CUSTOM_FONT_FILES, MAX_NATIVE_CUSTOM_FONT_BYTES as usize));
}

/// 합성 굵기는 장치 격자에 맞춘 글자 mask 대신 원 프로그램의 윤곽선을 채우고 그린다.
/// 모든 path를 먼저 확인하므로 fallback 전에 일부 글자만 그리는 경우는 없다.
pub(super) fn draw_synthetic_bold_paths(
    canvas: &Canvas,
    text: &str,
    font: &Font,
    origin: (f32, f32),
    paint: &Paint,
    raster_target: bool,
    pdf_source: Option<&str>,
) -> bool {
    let mut path_font = font.clone();
    path_font.set_hinting(skia_safe::FontHinting::None);
    path_font.set_baseline_snap(false);
    let glyphs = path_font.str_to_glyphs_vec(text);
    if glyphs.is_empty() {
        return false;
    }
    let Some(paths) = glyphs
        .iter()
        .map(|glyph| path_font.get_path(*glyph))
        .collect::<Option<Vec<_>>>()
    else {
        return false;
    };
    let mut positions = vec![Point::default(); glyphs.len()];
    path_font.get_pos(&glyphs, &mut positions, Some(origin.into()));
    let raster_paints = raster_target.then(|| {
        let mut fill = paint.clone();
        fill.set_style(skia_safe::paint::Style::Fill);
        let mut stroke = paint.clone();
        stroke.set_style(skia_safe::paint::Style::Stroke);
        // PDF의 얇은 획은 raster 장치의 한 단위보다 작게 소비하지 않는다.
        // 조판 좌표나 원래 em 획은 바꾸지 않고 현재 장치 변환만 사용한다.
        floor_stroke_to_device(canvas, &mut stroke, true);
        (fill, stroke)
    });
    for (path, position) in paths.iter().zip(&positions) {
        canvas.save();
        canvas.translate((position.x, position.y));
        if let Some((fill, stroke)) = &raster_paints {
            canvas.draw_path(path, fill);
            canvas.draw_path(path, stroke);
        } else {
            // Vector 출력의 획은 출력 장치의 해상도가 정해질 때까지 em 단위로 보존한다.
            canvas.draw_path(path, paint);
        }
        canvas.restore();
    }
    if let Some(source) = pdf_source {
        // The painted paths have no text mapping. Keep the original cluster
        // (including compatibility substitutions) at the same absolute positions.
        // No text is added on the fallback path, where draw_str owns it.
        let mut invisible = Paint::default();
        invisible.set_alpha(0);
        canvas.draw_glyphs_utf8(
            &glyphs,
            &positions,
            &vec![0; glyphs.len()],
            source,
            (0.0, 0.0),
            &path_font,
            &invisible,
        );
    }
    true
}

/// 시스템의 합성 weight를 제거하되 같은 font program·collection·가변 축을 보존한다.
/// 실제 Bold 또는 판정 근거가 없는 프로그램은 변경하지 않는다.
pub(super) fn unemboldened_typeface(font_mgr: &FontMgr, typeface: &Typeface) -> Option<Typeface> {
    physical_face(font_mgr, typeface, SyntheticStyle::Weight)
}

fn physical_face(
    font_mgr: &FontMgr,
    typeface: &Typeface,
    style: SyntheticStyle,
) -> Option<Typeface> {
    let key = (typeface.unique_id(), style);
    PHYSICAL_FACES.with(|cache| {
        let mut cache = cache.borrow_mut();
        let resolved = cache.get(key).unwrap_or_else(|| {
            let prepared = match style {
                SyntheticStyle::Weight => regular_program_typeface(font_mgr, typeface),
                SyntheticStyle::Slant => physical_upright_typeface(font_mgr, typeface),
            };
            let bytes = prepared.as_ref().map_or(0, |(_, bytes)| *bytes);
            let face = prepared.map(|(face, _)| face);
            cache.insert(key, face.clone(), bytes);
            face
        });
        match resolved? {
            PhysicalFace::Original => Some(typeface.clone()),
            PhysicalFace::Reopened(face) => Some(face),
        }
    })
}

fn regular_program_typeface(
    font_mgr: &FontMgr,
    typeface: &Typeface,
) -> Option<(PhysicalFace, usize)> {
    let coordinates = typeface.variation_design_position().unwrap_or_default();
    let weight = coordinates
        .iter()
        .find(|coordinate| coordinate.axis == u32::from_be_bytes(*b"wght").into());
    if weight.is_some_and(|coordinate| coordinate.value >= 600.0) {
        return None;
    }
    if *typeface.font_style().weight() < 600 {
        return Some((PhysicalFace::Original, 0));
    }
    let mut os2 = [0; 6];
    if typeface.get_table_data(u32::from_be_bytes(*b"OS/2"), &mut os2) != os2.len() {
        return None;
    }
    let program_weight = weight.map_or(
        f32::from(u16::from_be_bytes([os2[4], os2[5]])),
        |coordinate| coordinate.value,
    );
    if !(1.0..600.0).contains(&program_weight) {
        return None;
    }
    // fontconfig의 embolden은 Font::set_embolden(false)로 해제되지 않는다.
    // SFNT 자체를 다시 열어 OS가 덧붙인 가상 weight만 제외한다.
    let (bytes, index) = reopenable_program(typeface)?;
    let (data, owned) = bytes.into_data();
    let mut regular = font_mgr.new_from_data(data, index)?;
    if !coordinates.is_empty() {
        let mut arguments = FontArguments::new().set_variation_design_position(VariationPosition {
            coordinates: &coordinates,
        });
        arguments.set_collection_index(index as usize);
        regular = regular.clone_with_arguments(&arguments)?;
    }
    // 시스템이 붙인 기울임은 SFNT에 남지 않는다. 독립적인 각도 근거 없이
    // 다른 기울임으로 바꾸지 않고 기존 paint를 유지한다.
    if regular.font_style().slant() != typeface.font_style().slant() {
        return None;
    }
    Some((PhysicalFace::Reopened(regular), owned))
}

/// fontconfig가 일반 프로그램에 붙인 가상 slant를 paint의 합성 shear와 구분한다.
/// 실제 italic/oblique 프로그램과 활성 slnt/ital 축은 그대로 사용한다.
pub(super) fn unobliqued_typeface(font_mgr: &FontMgr, typeface: &Typeface) -> Option<Typeface> {
    if typeface.font_style().slant() == skia_safe::font_style::Slant::Upright {
        return None;
    }
    physical_face(font_mgr, typeface, SyntheticStyle::Slant)
}

fn physical_upright_typeface(
    font_mgr: &FontMgr,
    typeface: &Typeface,
) -> Option<(PhysicalFace, usize)> {
    let coordinates = typeface.variation_design_position().unwrap_or_default();
    if coordinates.iter().any(|coordinate| {
        (coordinate.axis == u32::from_be_bytes(*b"ital").into()
            || coordinate.axis == u32::from_be_bytes(*b"slnt").into())
            && coordinate.value != 0.0
    }) {
        return None;
    }
    let (bytes, index) = reopenable_program(typeface)?;
    let parsed = ttf_parser::Face::parse(&bytes, index).ok()?;
    if parsed.is_italic() || parsed.is_oblique() || parsed.italic_angle() != 0.0 {
        return None;
    }
    let (data, owned) = bytes.into_data();
    let mut physical = font_mgr.new_from_data(data, index)?;
    if !coordinates.is_empty() {
        let mut arguments = FontArguments::new().set_variation_design_position(VariationPosition {
            coordinates: &coordinates,
        });
        arguments.set_collection_index(index as usize);
        physical = physical.clone_with_arguments(&arguments)?;
    }
    (physical.font_style().slant() == skia_safe::font_style::Slant::Upright)
        .then_some((PhysicalFace::Reopened(physical), owned))
}
