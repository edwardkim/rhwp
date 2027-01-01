//! 잉크를 그리지 않는 빈칸 제어와 글꼴이 표시하는 문자를 구분한다.
//! 전진폭·줄 점유·장식은 측정과 배치가 별도로 소유한다.

/// HWP의 빈칸 제어와 줄 구분은 문자 글리프를 그리지 않는다.
/// 그 밖의 Unicode 공백은 이 속성만으로 빈 glyph라고 단정하지 않는다.
/// 실제 cmap의 빈 glyph는 그려도 잉크가 없고, U+3000처럼 윤곽이 있는 문자는 보존된다.
pub(crate) fn is_nonprinting_character(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            ' ' | '\u{00a0}' | '\u{2007}' | '\u{202f}' | '\u{2028}' | '\u{2029}'
        )
}

pub(crate) fn is_nonprinting_cluster(text: &str) -> bool {
    text.chars().all(is_nonprinting_character)
}

/// Unicode `Emoji_Presentation=Yes`다. 숫자·`©`·`☎`처럼 문자 표시가 기본이면 false다.
pub(crate) fn has_default_emoji_presentation(character: char) -> bool {
    use unicode_properties::{EmojiStatus, UnicodeEmoji};
    matches!(
        character.emoji_status(),
        EmojiStatus::EmojiPresentation
            | EmojiStatus::EmojiPresentationAndModifierBase
            | EmojiStatus::EmojiPresentationAndEmojiComponent
            | EmojiStatus::EmojiPresentationAndModifierAndEmojiComponent
    )
}

/// A printable sign with no glyph uses a visible missing-glyph mark at its
/// original advance. Controls, spaces, combining marks and PUA have their own owners.
pub(crate) fn visible_missing_sign(ch: char) -> bool {
    use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};
    matches!(
        ch.general_category_group(),
        GeneralCategoryGroup::Number | GeneralCategoryGroup::Punctuation
    ) || super::font_symbol_coverage::is_visible_symbol(ch)
}
