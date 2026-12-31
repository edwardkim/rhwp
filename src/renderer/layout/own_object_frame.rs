//! 자기 글줄을 아래로 민 자리차지 개체의 세로 자리.

use super::{LayoutEngine, RenderNode};
use crate::model::paragraph::Paragraph;
use crate::renderer::float_placement::ObjectColumn;
use crate::renderer::{hwpunit_to_px, px_to_hwpunit, style_resolver::ResolvedStyleSet};

/// 자기 글줄을 아래로 민 자리차지 개체의 세로 자리(px).
pub(super) struct OwnObjectFrame {
    /// 세로 오프셋을 재는 자리.
    pub(super) origin: f64,
    /// 이 개체까지 놓은 뒤 다음 문단의 흐름이 시작할 수 있는 가장 위. 개체가 다음 문단의 첫 줄보다
    /// 아래에 있으면 개체가 든 줄의 상단이다.
    pub(super) next_flow: f64,
    /// 다음 문단의 첫 줄보다 아래에 있어, 그 뒤에 닿는 문단을 밀 띠의 위·아래끝.
    pub(super) below_next: Option<(f64, f64)>,
    /// 개체가 든 줄의 그려진 위끝과 그 줄의 세로 위치.
    pub(super) own_row: (f64, i32),
}

impl LayoutEngine {
    /// 자기 글줄을 아래로 민 자리차지 개체의 자리. 개체가 든 줄의 그려진 자리에서 되짚으므로
    /// 흐름이 문단을 어디에 두었든 글줄과 어긋나지 않는다. 그 줄이 이 단에 없으면 `None`이다.
    pub(super) fn own_object_frame(
        &self,
        col_node: &RenderNode,
        section_index: usize,
        paragraphs: &[Paragraph],
        para_index: usize,
        control_index: usize,
        styles: &ResolvedStyleSet,
    ) -> Option<OwnObjectFrame> {
        let style = |index: usize| {
            styles
                .para_styles
                .get(paragraphs.get(index)?.para_shape_id as usize)
        };
        let before = |index: usize| style(index).map_or(0.0, |style| style.spacing_before);
        let previous_gap = para_index
            .checked_sub(1)
            .and_then(style)
            .map_or(0.0, |style| style.spacing_after);
        let line_top = |line: usize| {
            super::picture_footnote::emitted_text_line_top(
                &col_node.children,
                section_index,
                para_index,
                line,
            )
        };
        let next_row = paragraphs
            .get(para_index + 1)
            .and_then(|next| next.line_segs.first())
            .map(|line| {
                let after = style(para_index).map_or(0.0, |style| style.spacing_after);
                (
                    px_to_hwpunit(after + before(para_index + 1), self.dpi),
                    line.line_height,
                )
            });
        let (row, origin, band, pushes_next) = crate::renderer::float_placement::object_band_rows(
            paragraphs,
            para_index,
            px_to_hwpunit(before(para_index), self.dpi),
            px_to_hwpunit(previous_gap, self.dpi),
            ObjectColumn::from_px(col_node.bbox.x, col_node.bbox.width, self.dpi),
        )?
        .object_from_own_row(control_index, next_row, |row| line_top(row - 1).is_none())?;
        let own_line = line_top(row)?;
        let (top, bottom) = (
            own_line + hwpunit_to_px(band.start, self.dpi),
            own_line + hwpunit_to_px(band.end, self.dpi),
        );
        // 띠에 밀린 다음 문단은 위 간격 없이 띠 바로 아래에서 시작한다.
        Some(OwnObjectFrame {
            origin: own_line + hwpunit_to_px(origin, self.dpi),
            next_flow: if pushes_next {
                bottom - before(para_index + 1)
            } else {
                own_line
            },
            below_next: (!pushes_next).then_some((top, bottom)),
            own_row: (
                own_line,
                paragraphs[para_index].line_segs.get(row)?.vertical_pos,
            ),
        })
    }
}
