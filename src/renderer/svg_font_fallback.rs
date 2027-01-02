//! `usvg`가 찾지 못한 글자의 대체 글꼴을 정한다.

use resvg::usvg::{
    self,
    fontdb::{Database, Source, ID},
};
use ttf_parser::{Face, Tag};

use super::font_cmap::{glyph_index, high_glyph};
use super::text_font_presentation::copy_outline_tables;

/// `usvg`가 글자를 찾지 못했을 때, 이미 고른 글꼴에 32768 이상의 글리프로 들어 있으면 그 글꼴로 그리게 한다.
///
/// `usvg`와 `rustybuzz`는 `ttf-parser`로 cmap을 읽는다. 같은 글꼴의 cmap만 format 12로 옮긴 사본을 그
/// 해석 안에서 대체 글꼴로 준다. 그런 글자가 없으면 기본 선택과 같다.
pub(crate) fn fallback_selector() -> usvg::FallbackSelectionFn<'static> {
    own_glyph_first(usvg::FontResolver::default_fallback_selector())
}

/// [`fallback_selector`]의 판정을 `otherwise` 앞에 둔다.
pub(crate) fn own_glyph_first(
    otherwise: usvg::FallbackSelectionFn<'static>,
) -> usvg::FallbackSelectionFn<'static> {
    Box::new(move |character, used, database| {
        used.iter()
            .find_map(|id| readable_face(database, *id, character, used))
            .or_else(|| otherwise(character, used, database))
    })
}

fn readable_face(
    database: &mut std::sync::Arc<Database>,
    id: ID,
    character: char,
    used: &[ID],
) -> Option<ID> {
    let has_glyph = database.with_face_data(id, |data, index| {
        high_glyph(&Face::parse(data, index).ok()?, u32::from(character))
    })?;
    has_glyph?;
    let name = format!("rhwp cmap {id}");
    if let Some(copy) = database.faces().find(|face| face.post_script_name == name) {
        return (!used.contains(&copy.id)).then_some(copy.id);
    }
    let program = database.with_face_data(id, |data, index| {
        readable_program(&Face::parse(data, index).ok()?)
    })??;
    let mut info = database.face(id)?.clone();
    info.source = Source::Binary(std::sync::Arc::new(program));
    info.index = 0;
    info.families = vec![(name.clone(), info.families.first()?.1)];
    info.post_script_name = name;
    Some(std::sync::Arc::make_mut(database).push_face_info(info))
}

/// 나머지 표는 그대로 두고 cmap을 format 12 하나로 바꾼 글꼴.
fn readable_program(face: &Face<'_>) -> Option<Vec<u8>> {
    let cmap = format12(
        &(0x20..=0xFFFFu32)
            .filter_map(char::from_u32)
            .filter_map(|ch| Some((u32::from(ch), glyph_index(face, ch).filter(|g| g.0 != 0)?.0)))
            .collect::<Vec<_>>(),
    );
    let raw = face.raw_face();
    let tags = raw.table_records.into_iter().map(|r| r.tag).collect();
    copy_outline_tables(tags, face.tables().cff.is_some(), &[], |tag| {
        if tag == Tag::from_bytes(b"cmap") {
            Some(cmap.as_slice())
        } else {
            raw.table(tag)
        }
    })
}

/// 플랫폼 3, 인코딩 10의 format 12 표 하나를 담은 cmap.
fn format12(mappings: &[(u32, u16)]) -> Vec<u8> {
    let mut groups: Vec<(u32, u32, u32)> = Vec::new();
    for &(code, glyph) in mappings {
        let glyph = u32::from(glyph);
        match groups.last_mut() {
            Some((start, end, first)) if *end + 1 == code && *first + (code - *start) == glyph => {
                *end = code
            }
            _ => groups.push((code, code, glyph)),
        }
    }
    let count = groups.len() as u32;
    let mut cmap = Vec::with_capacity(28 + groups.len() * 12);
    for value in [0u16, 1, 3, 10, 0, 12, 12, 0] {
        cmap.extend_from_slice(&value.to_be_bytes());
    }
    for value in [16 + count * 12, 0, count] {
        cmap.extend_from_slice(&value.to_be_bytes());
    }
    for (start, end, glyph) in groups {
        for value in [start, end, glyph] {
            cmap.extend_from_slice(&value.to_be_bytes());
        }
    }
    cmap
}
