use super::{element_max_x, element_max_y, Node, PlayError, Rect, SVGPlayer};
use crate::wmf::imports::BTreeMap;
use std::rc::Rc;

/// 출력 SVG에 싣는 클립 사각형의 한도.
const EMITTED_CLIP_RECT_LIMIT: usize = 262_144;
/// 그리지 않은 중간 영역까지 포함해 계산하는 클립 사각형의 한도.
const CLIP_WORK_LIMIT: usize = 4_194_304;

/// 클립을 지정한 시점의 창 변환으로 고정한 장치 좌표다.
/// 뒤의 창 원점 변경이나 DC 복원이 이미 발행한 그림의 클립을 다시 옮기지 않는다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DeviceClipBounds {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

/// DC가 선택한 클립. SaveDC와 출력 정의가 같은 영역을 공유한다.
#[derive(Debug)]
pub(super) struct DeviceClip {
    id: String,
    region: Vec<DeviceClipBounds>,
}

impl DeviceClip {
    pub(super) fn id(&self) -> &str {
        &self.id
    }

    /// 사각형 하나로 나타낼 수 없는 영역인지 알려준다.
    pub(super) fn is_complex(&self) -> bool {
        self.region.len() > 1
    }
}

impl DeviceClipBounds {
    fn intersect(self, other: Self) -> Self {
        let left = self.left.max(other.left);
        let top = self.top.max(other.top);
        Self {
            left,
            top,
            right: self.right.min(other.right).max(left),
            bottom: self.bottom.min(other.bottom).max(top),
        }
    }

    fn is_empty(self) -> bool {
        self.left >= self.right || self.top >= self.bottom
    }
}

impl DeviceClipBounds {
    fn subtract(self, other: Self) -> Vec<Self> {
        let overlap = self.intersect(other);
        if overlap.is_empty() {
            return vec![self];
        }
        // 겹치지 않는 네 부분으로 분리한다. 이후 제외 영역도 같은 부분들에서
        // 빼므로 서로 겹친 제외 사각형이 다시 나타나지 않는다.
        [
            Self {
                bottom: overlap.top,
                ..self
            },
            Self {
                top: overlap.bottom,
                ..self
            },
            Self {
                right: overlap.left,
                top: overlap.top,
                bottom: overlap.bottom,
                ..self
            },
            Self {
                left: overlap.right,
                top: overlap.top,
                bottom: overlap.bottom,
                ..self
            },
        ]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect()
    }
}

impl SVGPlayer {
    fn device_clip_rect(&self, rect: &Rect) -> DeviceClipBounds {
        let (x1, y1) = self
            .context_current
            .window
            .to_device(f32::from(rect.left), f32::from(rect.top));
        let (x2, y2) = self
            .context_current
            .window
            .to_device(f32::from(rect.right), f32::from(rect.bottom));
        DeviceClipBounds {
            left: x1.min(x2),
            top: y1.min(y2),
            right: x1.max(x2),
            bottom: y1.max(y2),
        }
    }

    fn install_clip_region(
        &mut self,
        record: usize,
        mut region: Vec<DeviceClipBounds>,
    ) -> Result<(), PlayError> {
        if region.is_empty() {
            region.push(DeviceClipBounds {
                left: 0.0,
                top: 0.0,
                right: 0.0,
                bottom: 0.0,
            });
        }
        if self
            .current_clip
            .as_ref()
            .is_some_and(|clip| clip.region == region)
        {
            return Ok(());
        }
        // 제외 레코드가 이어지면 영역 계산량이 제곱으로 늘 수 있으므로 계산에도 한도를 둔다.
        self.clip_work = self
            .clip_work
            .checked_add(region.len())
            .filter(|&count| count <= CLIP_WORK_LIMIT)
            .ok_or_else(|| PlayError::InvalidRecord {
                cause: "WMF clip region exceeds the work budget".to_owned(),
            })?;
        self.current_clip = Some(Rc::new(DeviceClip {
            id: format!("clip{record}"),
            region,
        }));
        Ok(())
    }

    /// 현재 클립을 실제로 쓰는 요소에 붙일 참조를 돌려준다.
    ///
    /// GDI의 제외·교차 레코드는 DC 상태만 바꾸고 그리지 않는다. 출력 정의와 그 한도는
    /// 이 클립으로 처음 그릴 때 한 번만 소비한다. 레코드마다 소비하면 그림에 쓰이지 않은
    /// 중간 영역이 한도를 채워 정상 WMF 전체가 변환에 실패한다.
    pub(super) fn reference_current_clip(&mut self) -> Option<String> {
        let clip = self.current_clip.clone()?;
        if !self.clip_bounds.contains_key(&clip.id) {
            self.clip_rect_count = self.clip_rect_count.saturating_add(clip.region.len());
            if self.clip_rect_count > EMITTED_CLIP_RECT_LIMIT {
                // 요소 기록은 실패를 돌려주지 않으므로 generate가 이 값을 보고 거부한다.
                return None;
            }
            let mut definition = Node::new("clipPath")
                .set("id", &clip.id)
                .set("clipPathUnits", "userSpaceOnUse");
            for part in &clip.region {
                let mut rect = Node::new("rect")
                    .set("x", part.left)
                    .set("y", part.top)
                    .set("width", part.right - part.left)
                    .set("height", part.bottom - part.top);
                // 나눈 조각은 서로 변을 맞댄다. 경계를 흐리면 한 영역 안에 틈이 비친다.
                if clip.is_complex() {
                    rect = rect.set("shape-rendering", "crispEdges");
                }
                definition = definition.add(rect);
            }
            self.definitions.push(definition);
            self.clip_bounds.insert(clip.id.clone(), Rc::clone(&clip));
        }
        Some(format!("url(#{})", clip.id))
    }

    /// 한도를 넘겨 클립을 싣지 못한 그림은 잘리지 않은 채 내보내지 않는다.
    pub(super) fn check_emitted_clip_budget(clip_rect_count: usize) -> Result<(), PlayError> {
        if clip_rect_count > EMITTED_CLIP_RECT_LIMIT {
            return Err(PlayError::InvalidRecord {
                cause: "WMF clip region exceeds the rectangle budget".to_owned(),
            });
        }
        Ok(())
    }

    pub(super) fn install_device_clip(
        &mut self,
        record: usize,
        rect: &Rect,
        intersect: bool,
    ) -> Result<(), PlayError> {
        let bounds = self.device_clip_rect(rect);
        let region = match self.current_clip.as_ref().filter(|_| intersect) {
            Some(clip) => clip
                .region
                .iter()
                .map(|part| part.intersect(bounds))
                .filter(|part| !part.is_empty())
                .collect(),
            None => vec![bounds],
        };
        self.install_clip_region(record, region)
    }

    pub(super) fn exclude_device_clip(
        &mut self,
        record: usize,
        rect: &Rect,
    ) -> Result<(), PlayError> {
        let bounds = self.device_clip_rect(rect);
        let (x, y, width, height) = self.context_current.window.as_view_box();
        let full = [DeviceClipBounds {
            left: f32::from(x),
            top: f32::from(y),
            right: f32::from(x) + f32::from(width),
            bottom: f32::from(y) + f32::from(height),
        }];
        let region = self
            .current_clip
            .as_ref()
            .map_or(full.as_slice(), |clip| clip.region.as_slice())
            .iter()
            .flat_map(|part| part.subtract(bounds))
            .collect();
        self.install_clip_region(record, region)
    }
}

/// 클립이 없는 요소는 기존 자동 확장을 유지한다. 있는 요소는 같은 클립의
/// 실제 표시 부분만 외곽에 포함하며, 파일의 원래 그림 좌표·크기는 바꾸지 않는다.
pub(super) fn visible_element_maxima(
    node: &Node,
    clips: &BTreeMap<String, Rc<DeviceClip>>,
) -> (Option<i32>, Option<i32>) {
    // GDI의 NULL_BRUSH와 NULL_PEN으로 만든 사각형은 창 밖에도 잉크가 없다.
    if node.has_name("rect")
        && node.attr("fill") == Some("none")
        && node.attr("stroke") == Some("none")
    {
        return (None, None);
    }
    let clip = node
        .shared_clip_reference()
        .and_then(|reference| reference.strip_prefix("url(#"))
        .and_then(|reference| reference.strip_suffix(')'))
        .and_then(|id| clips.get(id));
    // 클립을 바깥 묶음에 건 요소는 안쪽 요소 자신의 자리로 잰다.
    let node = node.clipped_element();
    let x = element_max_x(node);
    let y = element_max_y(node);
    let Some(clip) = clip else {
        return (x, y);
    };
    let left = node.attr("x").and_then(|x| x.parse::<f32>().ok());
    let top = node.attr("y").and_then(|y| y.parse::<f32>().ok());
    // 제외 후 남은 각 부분의 실제 보이는 외곽만 합친다.
    clip.region
        .iter()
        .filter(|part| {
            !part.is_empty()
                && !x.is_some_and(|right| right as f32 <= part.left)
                && !y.is_some_and(|bottom| bottom as f32 <= part.top)
                && !left.is_some_and(|left| left >= part.right)
                && !top.is_some_and(|top| top >= part.bottom)
        })
        .fold((None, None), |(max_x, max_y), part| {
            let right = x.map(|right| right.min(part.right.ceil() as i32));
            let bottom = y.map(|bottom| bottom.min(part.bottom.ceil() as i32));
            (max_x.max(right), max_y.max(bottom))
        })
}
