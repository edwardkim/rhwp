//! 문단 하나 또는 쪽 항목 하나만 보고 답하는 조판 질의.
//!
//! 쪽 나눔(`typeset`·`pagination`), 배치(`layout`), 측정 커서(`height_cursor`)와 편집이 같은
//! 질문을 각자 정의하면 한쪽만 고쳐졌을 때 답이 갈린다. 문서 형식·편집 상태·앞뒤 문단을
//! 보지 않는 판정만 여기에 둔다.

use super::float_placement::{is_para_topbottom_float, signed_hwpunit};
use super::hwpunit_to_px;
use super::pagination::PageItem;
use crate::model::control::Control;
use crate::model::paragraph::{LineSeg, Paragraph};

/// 공백을 포함해 글자가 있는가. 제어 문자와 개체 대체 문자(`\u{FFFC}`)는 글자로 세지 않는다.
///
/// [#4626] 도형만 있는 문단의 표준형(`text == "\u{FFFC}"`)도 빈 텍스트로 본다.
pub(crate) fn para_has_visible_text(para: &Paragraph) -> bool {
    para.text.chars().any(|c| c > '\u{001F}' && c != '\u{FFFC}')
}

/// 공백이 아닌 글자가 있는가. 저장 줄이 없는 공백 개체 호스트도 글자가 있는 것으로 본다.
pub(crate) fn para_has_non_whitespace_text(para: &Paragraph) -> bool {
    para.text
        .chars()
        .any(|c| c > '\u{001F}' && c != '\u{FFFC}' && !c.is_whitespace())
        || crate::renderer::is_unstored_whitespace_object_host(para)
}

/// 마지막 줄의 양수 줄 간격(px). 없거나 0 이하면 0이다.
pub(crate) fn para_line_spacing_px(para: &Paragraph, dpi: f64) -> f64 {
    para.line_segs
        .last()
        .filter(|seg| seg.line_spacing > 0)
        .map(|seg| hwpunit_to_px(seg.line_spacing, dpi))
        .unwrap_or(0.0)
}

/// 한/글이 저장한 줄이 아니라 rhwp가 만들어 넣은 줄인가.
pub(crate) fn is_synthetic_line_seg(ls: &LineSeg) -> bool {
    ls.tag & 0x80000000 != 0
}

/// 마지막 저장 줄의 세로 위치가 음수로 되감긴 문단에서, 되감기 전 양수 줄들의 아래 끝.
pub(crate) fn positive_vpos_end_before_negative_wrap(para: &Paragraph) -> Option<i32> {
    let last_real = para
        .line_segs
        .iter()
        .rev()
        .find(|ls| !is_synthetic_line_seg(ls))?;
    if last_real.vertical_pos >= 0 {
        return None;
    }

    para.line_segs
        .iter()
        .filter(|ls| !is_synthetic_line_seg(ls) && ls.vertical_pos > 0)
        .map(|ls| ls.vertical_pos.saturating_add(ls.line_height))
        .max()
}

/// `control_index` 뒤에 세로 오프셋이 0 이하인 자리차지 표가 더 있는가.
pub(crate) fn has_following_non_positive_visible_float(
    para: &Paragraph,
    control_index: usize,
) -> bool {
    para.controls
        .iter()
        .skip(control_index + 1)
        .any(|ctrl| match ctrl {
            Control::Table(table) => {
                is_para_topbottom_float(&table.common)
                    && signed_hwpunit(table.common.vertical_offset) <= 0
            }
            _ => false,
        })
}

/// 글자 없이 자리차지 표를 다는 문단인가.
pub(crate) fn para_is_empty_topbottom_table_anchor(para: &Paragraph) -> bool {
    !para_has_visible_text(para)
        && para
            .controls
            .iter()
            .any(|ctrl| matches!(ctrl, Control::Table(t) if is_para_topbottom_float(&t.common)))
}

/// 글자처럼 취급한 수식인가.
pub(crate) fn is_treat_as_char_equation_control(ctrl: Option<&Control>) -> bool {
    matches!(ctrl, Some(Control::Equation(eq)) if eq.common.treat_as_char)
}

/// 글자 없이 글자처럼 취급한 그림·도형이 **하나라도** 있는 문단인가.
pub(crate) fn para_is_treat_as_char_picture_only(para: &Paragraph) -> bool {
    !para_has_visible_text(para)
        && para.controls.iter().any(|ctrl| match ctrl {
            Control::Picture(pic) => pic.common.treat_as_char,
            Control::Shape(shape) => shape.common().treat_as_char,
            _ => false,
        })
}

/// 어울림(비 `treat_as_char`) 개체를 문단이 품고 있는가.
///
/// 어울림 밴드 옆으로 흐르는 줄은 앞 문단과 같은 세로 위치를 정당하게 다시 쓰므로,
/// 저장된 vpos 충돌을 쪽 경계로 읽으면 안 되는 예외다.
pub(crate) fn para_has_floating_object(para: &Paragraph) -> bool {
    para.controls.iter().any(|c| {
        matches!(
            c,
            Control::Shape(_) | Control::Table(_) | Control::Picture(_) | Control::Equation(_)
        ) && !c.is_treat_as_char_object()
    })
}

/// 쪽 항목이 가리키는 문단 번호. 미주 구분선은 문단이 없다.
pub(crate) fn page_item_para_index(item: &PageItem) -> Option<usize> {
    match item {
        PageItem::FullParagraph { para_index }
        | PageItem::PartialParagraph { para_index, .. }
        | PageItem::Table { para_index, .. }
        | PageItem::PartialTable { para_index, .. }
        | PageItem::Shape { para_index, .. } => Some(*para_index),
        PageItem::EndnoteSeparator { .. } => None,
    }
}
