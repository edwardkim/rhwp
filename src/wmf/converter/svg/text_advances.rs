//! WMF의 원본 바이트 셀 전진을 해독한 문자열의 원점으로 연결한다.

use crate::wmf::parser::{CharacterSet, ExtTextOutOptions, META_EXTTEXTOUT};
use unicode_segmentation::UnicodeSegmentation;

pub(super) struct ExplicitTextAdvances<'a> {
    pub(super) cells: Vec<(&'a str, i32)>,
    pub(super) total: i32,
}

pub(super) fn explicit_advances<'a>(
    record: &META_EXTTEXTOUT,
    charset: CharacterSet,
    decoded: &'a str,
) -> Option<ExplicitTextAdvances<'a>> {
    if record.dx.is_empty()
        || record.dx.len() != record.string.len()
        || charset == CharacterSet::SYMBOL_CHARSET
        || record.fw_opts.contains(&ExtTextOutOptions::ETO_PDY)
        || record.fw_opts.contains(&ExtTextOutOptions::ETO_GLYPH_INDEX)
    {
        return None;
    }
    let encoding: &'static encoding_rs::Encoding = charset.into();
    let mut offset = 0;
    let mut advance = 0;
    let mut cells = Vec::new();
    for grapheme in decoded.graphemes(true) {
        // into_utf8가 제거한 NUL도 원본 Dx 셀의 순번은 차지한다.
        while record.string.get(offset) == Some(&0) {
            advance += i32::from(record.dx[offset]);
            offset += 1;
        }
        let (bytes, _, errors) = encoding.encode(grapheme);
        let end = offset.checked_add(bytes.len())?;
        if errors || record.string.get(offset..end)? != bytes.as_ref() {
            return None;
        }
        let cell_advance = record.dx[offset..end]
            .iter()
            .map(|&dx| i32::from(dx))
            .sum::<i32>();
        // GDI가 EMF→WMF로 내릴 때 글꼴 문자 집합에 없는 글자(예: U+200B)는 `?`(0x3F)로
        // 바뀌고 Dx에는 원래 글자의 폭 0이 남는다. 한/글은 이 자리에 아무것도 그리지
        // 않는다. 전진 0인 `?` 셀만 그리지 않고 전진(0)은 그대로 누적한다.
        if !(bytes.as_ref() == b"?" && cell_advance == 0) {
            cells.push((grapheme, advance));
        }
        advance += cell_advance;
        offset = end;
    }
    while record.string.get(offset) == Some(&0) {
        advance += i32::from(record.dx[offset]);
        offset += 1;
    }
    (offset == record.string.len()).then_some(ExplicitTextAdvances {
        cells,
        total: advance,
    })
}
