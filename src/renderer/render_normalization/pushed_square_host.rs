//! host 줄이 바깥 상자 아래로 밀린 어울림 표를 렌더 사본에서 자리차지 배치로 읽는다.
//!
//! 어울림(Square) 표라도 옆에 글줄 자리가 없으면 한/글은 글 없는 host 줄을 표 아래에 둔다.
//! 저장 사다리가 `앞 문단 끝 + 표 바깥 상자 = host 줄` 로 이 형상을 증명하면 표와 host 줄의
//! 배치는 문단 기준 자리차지(TopAndBottom) 표와 같다. 조판·배치가 같은 자리차지 경로를
//! 소비하도록 렌더 사본의 배치 방식만 바꾸며 원본 문서는 그대로 둔다. 한 줄 글 host 의
//! 전폭 저장 줄과 그 폭 이상인 표도 옆 띠가 없어 같은 배치다.

use crate::model::control::Control;
use crate::model::paragraph::Paragraph;
use crate::model::shape::TextWrap;
use crate::renderer::style_resolver::ResolvedStyleSet;

/// 저장 사다리가 밀린 host 줄을 증명한 어울림 표 host 문단의 색인.
pub(crate) fn hosts<'a>(
    paragraphs: &'a [Paragraph],
    styles: &'a ResolvedStyleSet,
    dpi: f64,
) -> impl Iterator<Item = usize> + 'a {
    paragraphs
        .windows(2)
        .enumerate()
        .filter(move |(_, pair)| {
            let (prev, para) = (&pair[0], &pair[1]);
            let prev_spacing_after_hu = styles
                .para_styles
                .get(prev.para_shape_id as usize)
                .map_or(0, |style| {
                    crate::renderer::px_to_hwpunit(style.spacing_after, dpi)
                });
            let [Control::Table(table)] = para.controls.as_slice() else {
                return crate::renderer::stored_float_anchor::stored_square_table_pushes_inline_table_line(
                    prev,
                    prev_spacing_after_hu,
                    para,
                    dpi,
                );
            };
            crate::renderer::stored_float_anchor::stored_pushed_square_host_float_top_hu(
                Some(prev),
                prev_spacing_after_hu,
                para,
                table,
            )
            .is_some()
                || crate::renderer::stored_float_anchor::stored_split_square_host_line_below(
                    prev, para, table,
                )
                || crate::renderer::stored_float_anchor::stored_full_width_square_single_line_host(
                    para, table,
                )
        })
        .map(|(index, _)| index + 1)
}

/// [`hosts`] 가 고른 문단의 표를 자리차지 배치로 바꾼다.
pub(crate) fn reclassify(para: &mut Paragraph) {
    for control in para.controls.iter_mut() {
        if let Control::Table(table) = control {
            if matches!(table.common.text_wrap, TextWrap::Square) {
                table.common.text_wrap = TextWrap::TopAndBottom;
            }
        }
    }
}
