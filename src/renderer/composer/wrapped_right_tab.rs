//! 뒤 글이 다음 줄로 넘어간 오른쪽 탭의 줄 끝 자리.

use super::{hwpunit_to_px, ComposedParagraph};
use crate::model::paragraph::{Paragraph, TAB_EXT_PLACEHOLDER};
use crate::renderer::style_resolver::ResolvedStyleSet;
use crate::renderer::DEFAULT_DPI;

/// 오른쪽 탭 뒤 글이 줄에 남지 못하면 한/글은 그 탭의 폭을 0으로 저장하고 뒤 글을 다음
/// 줄로 넘긴다. 이때 탭은 줄 끝 빈칸과 같아 채움선을 찍지 않고, 앞 글은 줄 폭에 맞춰
/// 배분한다(문서 #730 11쪽 표 차례: 쪽 번호가 다음 줄로 넘어간 세 줄).
///
/// 폭이 남은 탭(#8480)과 정지가 줄 안에 있는 탭, 문단의 마지막 탭이 아닌 탭은 그대로 둔다.
pub(super) fn settle(
    composed: &mut ComposedParagraph,
    para: &Paragraph,
    styles: &ResolvedStyleSet,
) {
    if para.tab_extended.last() != Some(&TAB_EXT_PLACEHOLDER)
        || composed.tab_extended.len() != para.tab_extended.len()
        || para.stored_text_partition_is_dirty()
        || composed.lines.len() != para.line_segs.len()
        || para.text.matches('\t').count() != para.tab_extended.len()
    {
        return;
    }
    let Some(stop) = styles
        .para_styles
        .get(para.para_shape_id as usize)
        .and_then(|style| match style.tab_stops.as_slice() {
            [stop] if stop.tab_type == 1 && stop.fill_type != 0 => Some(stop.position),
            _ => None,
        })
    else {
        return;
    };
    let last = composed.lines.len().saturating_sub(1);
    let Some(line) = composed.lines[..last]
        .iter_mut()
        .rev()
        .find(|line| line.runs.iter().any(|run| run.text.contains('\t')))
    else {
        return;
    };
    if line.has_line_break || stop <= hwpunit_to_px(line.segment_width, DEFAULT_DPI) {
        return;
    }
    if let Some(run) = line.runs.last_mut() {
        if run.display_text.is_none() && run.text.ends_with('\t') {
            run.text.pop();
            run.text.push(' ');
        }
    }
}
