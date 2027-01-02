//! 글꼴 cmap에서 글자의 글리프를 찾는다.

use ttf_parser::{Face, GlyphId, Tag};

/// 글꼴의 유니코드 cmap이 글자에 배정한 글리프.
///
/// `ttf-parser` 0.25는 format 4의 `glyphIdArray` 값을 부호 있는 정수로 다시 읽어 32768 이상인 글리프를
/// 없는 글자로 돌려준다. 굴림·바탕처럼 글리프가 많은 글꼴의 한자가 여기에 든다. OpenType 사양은 이
/// 덧셈을 65536으로 나눈 나머지로 정하므로, 찾지 못한 글자만 원본 표에서 사양대로 다시 읽는다.
///
/// `usvg`와 `rustybuzz`도 `ttf-parser`로 cmap을 읽는다. `usvg`가 이 결과와 같은 글자를 그리게 하려면
/// `svg_font_fallback::fallback_selector`를 함께 넘긴다.
pub(crate) fn glyph_index(face: &Face<'_>, character: char) -> Option<GlyphId> {
    face.glyph_index(character)
        .or_else(|| high_glyph(face, u32::from(character)))
}

/// 유니코드 format 4 표가 배정한 32768 이상의 글리프.
pub(crate) fn high_glyph(face: &Face<'_>, code_point: u32) -> Option<GlyphId> {
    let code_point = u16::try_from(code_point).ok()?;
    if face.number_of_glyphs() <= 0x8000 {
        return None;
    }
    let cmap = face.raw_face().table(Tag::from_bytes(b"cmap"))?;
    (0..usize::from(u16_at(cmap, 2)?)).find_map(|index| {
        let record = 4 + index * 8;
        let (platform, encoding) = (u16_at(cmap, record)?, u16_at(cmap, record + 2)?);
        if platform != 0 && (platform, encoding) != (3, 1) {
            return None;
        }
        let offset =
            u32::from(u16_at(cmap, record + 4)?) << 16 | u32::from(u16_at(cmap, record + 6)?);
        let table = cmap.get(usize::try_from(offset).ok()?..)?;
        segment_glyph(table, code_point)
            .filter(|glyph| (0x8000..face.number_of_glyphs()).contains(glyph))
            .map(GlyphId)
    })
}

/// OpenType cmap format 4: 글자를 담은 첫 구간의 `idDelta`와 `idRangeOffset`으로 글리프를 정한다.
fn segment_glyph(table: &[u8], code_point: u16) -> Option<u16> {
    if u16_at(table, 0)? != 4 {
        return None;
    }
    let bytes = usize::from(u16_at(table, 6)?);
    let (ends, starts) = (14, 16 + bytes);
    let (mut low, mut high) = (0, bytes / 2);
    while low < high {
        let middle = (low + high) / 2;
        if u16_at(table, ends + middle * 2)? < code_point {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    let start = u16_at(table, starts + low * 2)?;
    if low >= bytes / 2 || start > code_point {
        return None;
    }
    let delta = u16_at(table, starts + bytes + low * 2)?;
    let range_position = starts + bytes * 2 + low * 2;
    let glyph = match u16_at(table, range_position)? {
        0 => return Some(code_point.wrapping_add(delta)),
        0xFFFF => return None,
        range => u16_at(
            table,
            range_position + usize::from(range) + usize::from(code_point - start) * 2,
        )?,
    };
    (glyph != 0).then(|| glyph.wrapping_add(delta))
}

fn u16_at(data: &[u8], offset: usize) -> Option<u16> {
    let bytes = data.get(offset..offset.checked_add(2)?)?;
    Some(u16::from_be_bytes([bytes[0], bytes[1]]))
}
