use super::SVGPlayer;

/// WMFC의 EMF 원문과 바깥 WMF에서 같은 순서로 나오는 그리기 레코드의 종류.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DrawRecord {
    MoveTo,
    LineTo,
    Polyline,
    Polygon,
    Rectangle,
    Text,
}

/// 그리기 레코드 하나와, 원문이 그 바로 앞에서 클립을 해제했는지 여부.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EnhancedDraw {
    pub(crate) record: DrawRecord,
    pub(crate) clip_released: bool,
}

impl SVGPlayer {
    /// EMF가 `EMR_EXTSELECTCLIPRGN`(RGN_COPY, 영역 없음)으로 푼 클립은 WMF로
    /// 옮겨지지 않을 수 있다. 같은 그리기 레코드 앞에서 함께 푼다. 종류가 어긋나면
    /// 두 순서가 대응하지 않는 그림이므로 남은 원문 증거를 쓰지 않는다.
    pub(super) fn release_enhanced_clip(&mut self, record: DrawRecord) {
        let Some(draw) = self.enhanced_draws.pop_front() else {
            return;
        };
        if draw.record != record {
            self.enhanced_draws.clear();
        } else if draw.clip_released {
            self.current_clip = None;
            self.context_current.clipping_region = None;
        }
    }
}
