//! 계산 빈 호스트의 표와 다음 글줄이 실제 점유하는 상자로 흐름을 결정한다.

use super::TypesetState;
use crate::renderer::float_placement::{FloatPushedFirstLine, ParagraphFloatFlow};
use crate::renderer::typeset::paragraph::metrics::FormattedParagraph;

impl TypesetState {
    pub(in crate::renderer::typeset) fn computed_float_owns_band(&self, owner: usize) -> bool {
        self.data
            .paragraph_float_placements
            .iter()
            .any(|(&(para, _), placement)| {
                para == owner
                    && matches!(placement.flow, ParagraphFloatFlow::ComputedEmptyHost { .. })
            })
    }

    /// 앞 계산 빈 호스트들의 표 배제 영역과 겹치는 줄 상자를 그 아래로 옮긴 위끝과,
    /// 그런 영역이 하나라도 있었는지를 돌려준다.
    /// 앞 간격은 글줄의 잉크 상자가 아니다. 자연 줄 원점을 먼저 정하고,
    /// 그 상자만 표와 겹칠 때 옮긴다. 표 위에 들어가는 줄은 그대로 둔다.
    /// 여러 밴드가 순서 없이 등록돼도 앞 밴드로 이동한 결과를 다시 확인한다.
    fn computed_float_line_top(
        &self,
        para_index: usize,
        natural_top: f64,
        height: f64,
    ) -> (f64, bool) {
        let mut line_top = natural_top;
        let mut handled = false;
        loop {
            let previous = line_top;
            for zone in &self.data.visible_float_exclusions {
                if zone.para_index >= para_index || !self.computed_float_owns_band(zone.para_index)
                {
                    continue;
                }
                handled = true;
                if line_top < zone.bottom && line_top + height > zone.top {
                    line_top = zone.bottom;
                }
            }
            if line_top == previous {
                break;
            }
        }
        (line_top, handled)
    }

    /// 글자처럼 취급한 표의 줄도 글줄이다. 앞 계산 빈 호스트의 표 배제 영역과
    /// 그 줄 상자가 겹치면 글 문단의 첫 줄과 같이 영역 아래에서 시작한다.
    /// 공통 배제 소비(`apply_visible_float_exclusions`)는 계산 호스트의 밴드를
    /// 첫 줄 계약에 맡기고 건너뛰므로, 표 문단은 여기서 같은 계약을 소비한다.
    /// 실제로 옮긴 경우에만 배치가 쓸 확정 원점을 남긴다.
    pub(in crate::renderer::typeset) fn resolve_computed_float_table_line(
        &mut self,
        para_index: usize,
        spacing_before: f64,
        line_height: f64,
    ) {
        if !line_height.is_finite() || line_height <= 0.0 || !spacing_before.is_finite() {
            return;
        }
        let natural_top = self.data.current_height + spacing_before;
        let (line_top, _) = self.computed_float_line_top(para_index, natural_top, line_height);
        if line_top <= natural_top + 0.5 {
            return;
        }
        let origin = line_top - spacing_before;
        self.data.current_height = origin;
        self.data.float_pushed_line_spacings.insert(
            para_index,
            FloatPushedFirstLine {
                origin: Some(origin),
                spacing_before,
            },
        );
    }

    pub(in crate::renderer::typeset) fn resolve_computed_float_first_line(
        &mut self,
        para_index: usize,
        fmt: &FormattedParagraph,
    ) {
        let height = fmt
            .line_heights
            .first()
            .copied()
            .unwrap_or(fmt.height_for_fit);
        if !height.is_finite() || height <= 0.0 {
            return;
        }
        let (line_top, handled) = self.computed_float_line_top(
            para_index,
            self.data.current_height + fmt.spacing_before,
            height,
        );
        if handled {
            let origin = line_top - fmt.spacing_before;
            self.data.current_height = origin;
            self.data.float_pushed_line_spacings.insert(
                para_index,
                FloatPushedFirstLine {
                    origin: Some(origin),
                    spacing_before: fmt.spacing_before,
                },
            );
        }
    }
}
