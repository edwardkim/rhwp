//! 점끌기 뒤 내용의 정렬 끝은 탭 정지다. 리더 여백은 이 끝을 옮기지 않는다.

use crate::renderer::composer::{effective_text_for_metrics, ComposedLine};
use crate::renderer::style_resolver::ResolvedStyleSet;
use crate::renderer::TextStyle;

use super::paragraph_layout::right_tab_block_width;
use super::text_measurement::{estimate_text_width_exact, find_next_tab_stop};

/// 단 기준의 오른쪽 정렬 목표. 저장 인라인 폭이 없는 자동 우단 경로도 공유한다.
pub(super) fn right_aligned_target(style: &TextStyle, has_stored_inline_tab: bool) -> Option<f64> {
    let stop = style
        .tab_stops
        .iter()
        .rev()
        .find(|tab| tab.tab_type == 1 && tab.fill_type != 0)?;
    let target = if !has_stored_inline_tab && style.available_width > 0.0 {
        style.text_start_offset + style.available_width
    } else {
        stop.position
    };
    target.is_finite().then_some(target)
}

/// 문자 모양·언어 경계로 나뉜 뒤쪽 내용도 하나의 정렬 블록으로 측정한다.
pub(super) fn block_width(
    style: &TextStyle,
    line: &ComposedLine,
    start: usize,
    styles: &ResolvedStyleSet,
) -> f64 {
    right_tab_block_width(
        &line.runs,
        start,
        styles,
        style.default_tab_width,
        &style.tab_stops,
        style.auto_tab_right,
        style.available_width,
        None,
        line.char_start,
    )
}

/// 저장 폭이 없는 탭이 명시적 오른쪽 정지에 걸리고, 정렬할 글이 이 런에서 시작해
/// 다음 런으로 이어진다. 이때 첫 조각만 정지에 붙이면 나머지가 정지를 넘어간다.
///
/// 문서 #346 4쪽의 `○ \t「기상법」은 …`은 한/글 Print에서 정지보다 긴 글이 탭 앞 글에
/// 바로 이어진다. 탭 뒤 전체 폭을 재면 전진은 0이 된다.
fn splits_block_at_right_stop(style: &TextStyle, before: &str, suffix: &str) -> bool {
    if suffix.trim().is_empty() {
        return false; // 다음 런에서 시작하는 블록은 교차 런 탭이 맡는다.
    }
    let stored = style
        .inline_tabs
        .get(before.matches('\t').count())
        .is_some_and(|ext| !crate::model::paragraph::tab_ext_is_placeholder(ext));
    if stored || style.tab_stops.is_empty() {
        return false;
    }
    let mut natural_style = style.clone();
    natural_style.right_tab_block_width_override = None;
    let start = style.line_x_offset + estimate_text_width_exact(before, &natural_style);
    let (_, kind, _) = find_next_tab_stop(
        start,
        &style.tab_stops,
        style.default_tab_width,
        style.auto_tab_right,
        style.available_width,
        style.text_start_offset,
    );
    kind == 1
}

pub(super) fn apply_cross_run_width(
    style: &mut TextStyle,
    text: &str,
    line: &ComposedLine,
    index: usize,
    styles: &ResolvedStyleSet,
) {
    let Some((_, suffix)) = text.rsplit_once('\t') else {
        return;
    };
    let following = &line.runs[index + 1..];
    if following.is_empty() || following.iter().any(|run| run.text.contains('\t')) {
        return;
    }
    let numeric_tail = suffix.chars().chain(
        following
            .iter()
            .flat_map(|run| effective_text_for_metrics(run).chars()),
    );
    let mut has_digit = false;
    let only_page_number = numeric_tail.into_iter().all(|ch| {
        has_digit |= ch.is_ascii_digit();
        ch.is_ascii_digit() || ch.is_whitespace()
    }) && has_digit;
    let tab_byte = text.rfind('\t').expect("suffix requires a tab");
    if !style.auto_tab_right
        && !(only_page_number && right_aligned_target(style, true).is_some())
        && !splits_block_at_right_stop(style, &text[..tab_byte], suffix)
    {
        return;
    }
    let mut natural_style = style.for_text_fragment(text[..tab_byte].chars().count() + 1);
    natural_style.right_tab_block_width_override = None;
    style.right_tab_block_width_override = Some(
        estimate_text_width_exact(suffix, &natural_style)
            + block_width(&natural_style, line, index + 1, styles),
    );
}
