//! [#10093] 스펙 범위 밖 기준 크기를 가진 글자가 놓인 줄의 그리기 규칙.
//!
//! 조판은 그 글자를 크기 0 으로 다루어 줄 위치·쪽 수를 지킨다
//! ([`crate::model::style::CharShape::layout_base_size`]). 그리기는 한/글 2020 의 출력을
//! 따른다 — 범위 밖 글자(`height="2000000000"`)가 하나라도 있는 줄은 그 글자뿐 아니라 같은
//! 줄의 다른 글자도 보이지 않고, 다른 줄은 저장된 위치 그대로 그려진다. 공개 샘플
//! `hwpx_sample2.hwpx` 의 본문만 바꾼 탐침 문서를 한/글 2020 으로 인쇄해 확인했다.
//! 한 줄에 범위 밖 글자가 하나뿐이면 한/글은 그 줄의 첫 글자와 끝 글자를 남기는데, 이것은
//! 전진폭 합이 넘친 결과로 보여 따르지 않는다.

use super::render_tree::{RenderNode, RenderNodeType};
use super::style_resolver::ResolvedStyleSet;

/// 범위 밖 크기 글자가 놓인 줄에서 글자 런을 걷어 낸다. 줄 상자와 개체는 남긴다.
pub(crate) fn hide_lines(root: &mut RenderNode, styles: &ResolvedStyleSet) {
    if !styles
        .char_styles
        .iter()
        .any(|style| style.size_out_of_range)
    {
        return;
    }
    hide_lines_in(root, styles);
}

fn hide_lines_in(node: &mut RenderNode, styles: &ResolvedStyleSet) {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) && line_has_out_of_range(node, styles)
    {
        node.children
            .retain(|child| !matches!(child.node_type, RenderNodeType::TextRun(_)));
    }
    for child in &mut node.children {
        hide_lines_in(child, styles);
    }
}

fn line_has_out_of_range(line: &RenderNode, styles: &ResolvedStyleSet) -> bool {
    line.children.iter().any(|child| match &child.node_type {
        RenderNodeType::TextRun(run) => run
            .char_shape_id
            .and_then(|id| styles.char_styles.get(id as usize))
            .is_some_and(|style| style.size_out_of_range),
        _ => false,
    })
}
