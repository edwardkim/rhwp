//! 글자로 되돌릴 수 없는 글리프를 쓴 쪽을 완성된 PDF에서 찾는다.
//!
//! 글자를 그리는 길이 여럿이라 그리는 쪽에서 세면 빠뜨리기 쉽다. Skia가 쓰는 형식만 읽는다.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;

use super::{find, number_after};

/// 글꼴 하나가 글자로 되돌릴 수 있는 글리프 번호.
#[derive(Default)]
struct Font {
    /// 글리프 번호 하나의 16진수 자릿수.
    digits: usize,
    readable: HashSet<u32>,
}

struct Pdf<'a> {
    objects: BTreeMap<usize, &'a [u8]>,
}

impl<'a> Pdf<'a> {
    /// `entries`는 `xref` 표의 항목 부분이다.
    fn new(bytes: &'a [u8], entries: &[u8]) -> Self {
        let objects = entries
            .chunks_exact(20)
            .enumerate()
            .take_while(|(_, entry)| entry[10] == b' ' && matches!(entry[17], b'n' | b'f'))
            .filter(|(_, entry)| entry[17] == b'n')
            .filter_map(|(number, entry)| {
                let offset: usize = std::str::from_utf8(&entry[..10]).ok()?.parse().ok()?;
                let body = bytes.get(offset..)?;
                let head = format!("{number} 0 obj\n");
                Some((number, body.strip_prefix(head.as_bytes())?))
            })
            .collect();
        Self { objects }
    }

    fn dictionary(&self, number: usize) -> Option<&'a [u8]> {
        let body = self.objects.get(&number)?;
        let end = [&b">> stream\n"[..], b"\nendobj"]
            .iter()
            .filter_map(|end| find(body, end))
            .min()?;
        Some(&body[..end])
    }

    fn stream(&self, number: usize) -> Option<Vec<u8>> {
        let dictionary = self.dictionary(number)?;
        let data = self.objects[&number][dictionary.len()..].strip_prefix(b">> stream\n")?;
        let (length, _) = number_after(dictionary, b"/Length ")?;
        let data = data.get(..length)?;
        if find(dictionary, b"/Filter").is_none() {
            return Some(data.to_vec());
        }
        let mut out = Vec::new();
        flate2::read::ZlibDecoder::new(data)
            .read_to_end(&mut out)
            .ok()?;
        Some(out)
    }

    fn font(&self, number: usize) -> Option<Font> {
        let dictionary = self.dictionary(number)?;
        let two_bytes = find(dictionary, b"/Subtype /Type0").is_some();
        let mut font = Font {
            digits: if two_bytes { 4 } else { 2 },
            ..Default::default()
        };
        let (map, _) = number_after(dictionary, b"/ToUnicode ")?;
        let map = String::from_utf8(self.stream(map)?).ok()?;
        let mut columns = 0;
        for line in map.lines() {
            let line = line.trim();
            if line.ends_with("beginbfchar") {
                columns = 2;
            } else if line.ends_with("beginbfrange") {
                columns = 3;
            } else if line.starts_with("endbf") {
                columns = 0;
            } else if columns != 0 {
                let codes: Option<Vec<u32>> = line
                    .split_whitespace()
                    .map(|code| code.strip_prefix('<')?.strip_suffix('>'))
                    .map(|code| u32::from_str_radix(code?.get(..code?.len().min(8))?, 16).ok())
                    .collect();
                match codes.as_deref() {
                    Some(&[glyph, text]) if columns == 2 => {
                        if is_text(text) {
                            font.readable.insert(glyph);
                        }
                    }
                    Some(&[first, last, text]) if columns == 3 && last <= 0xFFFF => {
                        font.readable.extend(
                            (first..=last)
                                .filter(|glyph| is_text(text.saturating_add(glyph - first))),
                        );
                    }
                    _ => return None,
                }
            }
        }
        if two_bytes {
            // 0번은 글꼴에 없는 글자를 대신하는 상자다.
            font.readable.remove(&0);
        }
        Some(font)
    }

    fn reads_every_glyph(&self, content: usize, fonts: &mut HashMap<usize, Font>) -> Option<bool> {
        let content = self.stream(content)?;
        let mut current = None;
        let mut name: &[u8] = b"";
        let mut shown: Vec<&[u8]> = Vec::new();
        let mut at = 0;
        while let Some(&byte) = content.get(at) {
            let rest = &content[at..];
            match byte {
                b'(' => at += literal(rest)?,
                b'<' if rest.get(1) == Some(&b'<') => at += 2,
                b'<' => {
                    let end = rest.iter().position(|byte| *byte == b'>')?;
                    shown.push(&rest[1..end]);
                    at += end + 1;
                }
                b'/' => {
                    let length = 1 + word(&rest[1..]);
                    name = &rest[1..length];
                    at += length;
                }
                byte if byte.is_ascii_alphabetic() => {
                    let length = word(rest);
                    match &rest[..length] {
                        b"Tf" => {
                            let number = std::str::from_utf8(name.strip_prefix(b"F")?).ok()?;
                            current = Some(number.parse().ok()?);
                        }
                        b"Tj" | b"TJ" => {
                            let number: usize = current?;
                            let font = match fonts.entry(number) {
                                std::collections::hash_map::Entry::Occupied(font) => {
                                    font.into_mut()
                                }
                                std::collections::hash_map::Entry::Vacant(slot) => {
                                    slot.insert(self.font(number)?)
                                }
                            };
                            for glyph in shown.iter().flat_map(|text| text.chunks(font.digits)) {
                                let glyph = std::str::from_utf8(glyph).ok()?;
                                let glyph = u32::from_str_radix(glyph, 16).ok()?;
                                if !font.readable.contains(&glyph) {
                                    return Some(false);
                                }
                            }
                        }
                        _ => {}
                    }
                    shown.clear();
                    at += length;
                }
                _ => at += 1,
            }
        }
        Some(true)
    }
}

/// UTF-16 값이 실제 글자인지. 네 자리를 넘으면 여러 글자나 서로게이트 쌍이다.
fn is_text(text: u32) -> bool {
    !matches!(text, 0 | 0xFEFF | 0xFFFE)
}

fn word(bytes: &[u8]) -> usize {
    bytes
        .iter()
        .take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'*' | b'_' | b'-'))
        .count()
}

/// 괄호로 감싼 글자열의 길이.
fn literal(bytes: &[u8]) -> Option<usize> {
    let mut depth = 0;
    let mut at = 0;
    loop {
        match bytes.get(at)? {
            b'\\' => at += 1,
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(at + 1);
                }
            }
            _ => {}
        }
        at += 1;
    }
}

/// 되돌릴 수 없는 글리프를 쓴 쪽의 순번. 어느 쪽인지 모르는 내용이면 `None`을 담는다.
pub(super) fn unreadable_pages(bytes: &[u8], entries: &[u8]) -> Vec<Option<usize>> {
    let pdf = Pdf::new(bytes, entries);
    let mut fonts = HashMap::new();
    let mut found = Vec::new();
    // 쪽 객체 번호는 쪽 순서로 붙는다.
    let mut page = 0;
    for &number in pdf.objects.keys() {
        let Some(dictionary) = pdf.dictionary(number) else {
            continue;
        };
        let (at, content) = if dictionary.starts_with(b"<</Type /Page\n") {
            page += 1;
            let Some((content, _)) = number_after(dictionary, b"/Contents ") else {
                continue;
            };
            (Some(page - 1), content)
        } else if find(dictionary, b"/Subtype /Form").is_some()
            && pdf.objects[&number][dictionary.len()..].starts_with(b">> stream")
        {
            (None, number)
        } else {
            continue;
        };
        // 읽지 못한 내용은 확인하지 못한 것이다.
        if pdf.reads_every_glyph(content, &mut fonts) != Some(true) {
            found.push(at);
        }
    }
    found
}
