use super::{element_max_x, element_max_y, Node, PlayError, Rect, SVGPlayer};
use crate::wmf::imports::BTreeMap;

/// 클립을 지정한 시점의 창 변환으로 고정한 장치 좌표다.
/// 뒤의 창 원점 변경이나 DC 복원이 이미 발행한 그림의 클립을 다시 옮기지 않는다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DeviceClipBounds {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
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
            .current_clip_id
            .as_ref()
            .and_then(|id| self.clip_bounds.get(id))
            == Some(&region)
        {
            return Ok(());
        }
        // 잘게 나뉜 사각형의 반복 저장에도 전체 재생 자원 한도를 적용한다.
        self.clip_rect_count = self
            .clip_rect_count
            .checked_add(region.len())
            .filter(|&count| count <= 262_144)
            .ok_or_else(|| PlayError::InvalidRecord {
                cause: "WMF clip region exceeds the rectangle budget".to_owned(),
            })?;
        let id = format!("clip{record}");
        let mut clip = Node::new("clipPath")
            .set("id", &id)
            .set("clipPathUnits", "userSpaceOnUse");
        for part in &region {
            clip = clip.add(
                Node::new("rect")
                    .set("x", part.left)
                    .set("y", part.top)
                    .set("width", part.right - part.left)
                    .set("height", part.bottom - part.top),
            );
        }
        self.definitions.push(clip);
        self.clip_bounds.insert(id.clone(), region);
        self.current_clip_id = Some(id);
        Ok(())
    }

    pub(super) fn install_device_clip(
        &mut self,
        record: usize,
        rect: &Rect,
        intersect: bool,
    ) -> Result<(), PlayError> {
        let bounds = self.device_clip_rect(rect);
        let previous = self
            .current_clip_id
            .as_ref()
            .and_then(|id| self.clip_bounds.get(id));
        let region = if intersect {
            previous.map_or_else(
                || vec![bounds],
                |parts| {
                    parts
                        .iter()
                        .map(|part| part.intersect(bounds))
                        .filter(|part| !part.is_empty())
                        .collect()
                },
            )
        } else {
            vec![bounds]
        };
        self.install_clip_region(record, region)
    }

    pub(super) fn exclude_device_clip(
        &mut self,
        record: usize,
        rect: &Rect,
    ) -> Result<(), PlayError> {
        let bounds = self.device_clip_rect(rect);
        let previous = self
            .current_clip_id
            .as_ref()
            .and_then(|id| self.clip_bounds.get(id));
        let (x, y, width, height) = self.context_current.window.as_view_box();
        let full = [DeviceClipBounds {
            left: f32::from(x),
            top: f32::from(y),
            right: f32::from(x) + f32::from(width),
            bottom: f32::from(y) + f32::from(height),
        }];
        let region = previous
            .map_or(full.as_slice(), Vec::as_slice)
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
    clips: &BTreeMap<String, Vec<DeviceClipBounds>>,
) -> (Option<i32>, Option<i32>) {
    // GDI의 NULL_BRUSH와 NULL_PEN으로 만든 사각형은 창 밖에도 잉크가 없다.
    if node.has_name("rect")
        && node.attr("fill") == Some("none")
        && node.attr("stroke") == Some("none")
    {
        return (None, None);
    }
    let x = element_max_x(node);
    let y = element_max_y(node);
    let clip = node
        .shared_clip_reference()
        .and_then(|reference| reference.strip_prefix("url(#"))
        .and_then(|reference| reference.strip_suffix(')'))
        .and_then(|id| clips.get(id));
    let Some(clip) = clip else {
        return (x, y);
    };
    let left = node.attr("x").and_then(|x| x.parse::<f32>().ok());
    let top = node.attr("y").and_then(|y| y.parse::<f32>().ok());
    // 제외 후 남은 각 부분의 실제 보이는 외곽만 합친다.
    clip.iter()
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
