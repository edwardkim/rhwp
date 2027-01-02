//! 문맥에 따라 이어지는 글자를 출력 경로의 한 shaping 입력으로 전달한다.

use unicode_properties::{GeneralCategory, UnicodeGeneralCategory};

fn script(text: &str) -> Option<u32> {
    let ch = text.chars().next()?;
    if !matches!(
        ch.general_category(),
        GeneralCategory::UppercaseLetter
            | GeneralCategory::LowercaseLetter
            | GeneralCategory::TitlecaseLetter
            | GeneralCategory::ModifierLetter
            | GeneralCategory::OtherLetter
            | GeneralCategory::NonspacingMark
            | GeneralCategory::SpacingMark
            | GeneralCategory::EnclosingMark
    ) {
        return None;
    }
    let first = ch as u32;
    match first {
        0x0590..=0x05ff | 0xfb1d..=0xfb4f => Some(1),
        0x0600..=0x08ff | 0xfb50..=0xfdff | 0xfe70..=0xfeff => Some(2),
        // 인도계 문자 블록은 각각 독립된 shaping 구간이다.
        0x0900..=0x0dff => Some(first / 128),
        0x0e00..=0x0e7f => Some(3),
        0x1780..=0x17ff => Some(4),
        0xa800..=0xa82f => Some(5), // Syloti Nagri
        0xa840..=0xa87f => Some(6), // Phags-pa
        _ => None,
    }
}

fn is_stacked_script_base(ch: char) -> bool {
    matches!(ch, '\u{0f40}'..='\u{0f6c}' | '\u{1000}'..='\u{1021}')
}

pub(crate) fn is_single_stacked_script_base(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(is_stacked_script_base) && chars.next().is_none()
}

fn continues_stacked_syllable(previous: &str, current: &str) -> bool {
    match (previous.chars().next(), current.chars().next()) {
        (
            Some('\u{0f40}'..='\u{0f6c}'),
            Some('\u{0f71}'..='\u{0f84}' | '\u{0f8d}'..='\u{0fbc}'),
        ) => true,
        (Some('\u{1000}'..='\u{1021}'), Some('\u{102b}'..='\u{103e}')) => true,
        (Some('\u{1000}'..='\u{1021}'), Some('\u{1000}'..='\u{1021}')) => {
            previous.ends_with('\u{1039}')
        }
        _ => false,
    }
}

pub(crate) fn coalesce(source: &str) -> Vec<(usize, &str)> {
    let mut result: Vec<(usize, &str)> = Vec::with_capacity(source.chars().count());
    // 묶음은 원문을 빠짐없이 순서대로 덮는다. 출력 인덱스는 문자 단위로 유지한다.
    let mut previous = None;
    let mut end_byte = 0;
    for (index, text) in super::layout::borrowed_clusters(source) {
        let current = script(text);
        // 이모지 ZWJ 시퀀스와 서로 다른 문자 체계는 합치지 않는다.
        // 공백·기호·비문맥 글자는 기존의 저장 원점을 그대로 유지한다.
        let joiner = matches!(text, "\u{200c}" | "\u{200d}");
        let continues_stack = result
            .last()
            .is_some_and(|(_, run)| continues_stacked_syllable(run, text));
        if continues_stack || (previous.is_some() && (current == previous || joiner)) {
            let (_, run) = result.last_mut().unwrap();
            *run = &source[end_byte - run.len()..end_byte + text.len()];
        } else {
            result.push((index, text));
        }
        end_byte += text.len();
        if !joiner {
            previous = current;
        }
    }
    result
}

pub(crate) fn is_contextual(text: &str) -> bool {
    let mut chars = text.chars();
    script(text).is_some()
        || (chars.next().is_some_and(is_stacked_script_base) && chars.next().is_some())
}
