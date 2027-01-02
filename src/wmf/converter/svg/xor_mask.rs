//! `META_SETROP2`가 정한 벡터 그리기 연산 중 SVG로 옮길 수 있는 것을 처리한다.
//!
//! GDI+는 도형 안의 그러데이션을 WMF에 적을 때 같은 띠 묶음 `P`를 `R2_XORPEN`으로 두 번
//! 칠하고, 그 사이에 도형 `M`을 검정 `R2_COPYPEN`으로 칠한다. 도형 밖에서는 `D ⊕ P ⊕ P = D`로
//! 바탕이 남고 안에서는 `0 ⊕ P = P`가 남으므로, 결과는 `M`으로 자른 `P` 한 벌과 같다.
//! 띠를 다각형 대신 단색 브러시의 `PATINVERT`(D ⊕ P) 사각형으로 적은 묶음도 같은 연산이다.
//! 띠는 한 축을 따라 늘어서거나, 네 변의 띠가 안쪽으로 겹겹이 줄어드는 사각 틀 모양으로
//! 늘어선다.

use super::{clipping::DeviceClip, node::Node, util::url_string};
use crate::wmf::{imports::BTreeMap, parser::BinaryRasterOperation};
use core::ops::Range;
use std::rc::Rc;

pub(super) const ROLE: &str = "data-rhwp-rop2";
const XOR: &str = "xor";
const COPY: &str = "copy";

/// [MS-WMF] 2.1.1.2 `R2_NOP`은 목적지 픽셀을 바꾸지 않는다.
pub(super) fn draws_nothing(mode: Option<BinaryRasterOperation>) -> bool {
    mode == Some(BinaryRasterOperation::R2_NOP)
}

/// 획 없는 단색 벡터 도형에 마무리 단계가 읽을 연산을 적는다.
pub(super) fn tag(node: Node, mode: Option<BinaryRasterOperation>) -> Node {
    if node.attr("stroke") != Some("none") || !node.attr("fill").is_some_and(|f| f.starts_with('#'))
    {
        return node;
    }
    match mode {
        Some(BinaryRasterOperation::R2_XORPEN) => node.set(ROLE, XOR),
        None | Some(BinaryRasterOperation::R2_COPYPEN) => node.set(ROLE, COPY),
        _ => node,
    }
}

/// PostScript 경로로 자르는 동안 흑백 무늬로 찍은 도형을 도형 전체의 마스크로 적는다.
///
/// 도형의 무늬는 화면용 마스크다. 인쇄 경로는 같은 도형을 `CLIP_TO_PATH`로 잘라 두고
/// `POSTSCRIPT_IGNORE`로 무늬를 건너뛰므로 도형 안이 띠의 색으로 꽉 찬다.
/// 실측(문서 #641 120쪽, 한/글 2020 Print): 8×8 절반 무늬인데 도형이 단색 (153, 204, 0)이다.
pub(super) fn tag_path_mask(node: Node) -> Node {
    if node.attr("stroke") != Some("none") {
        return node;
    }
    node.set("fill", "#000000").set(ROLE, COPY)
}

/// 단색 브러시의 `PATINVERT` 사각형에 같은 연산을 적는다.
pub(super) fn tag_solid_invert(node: Node) -> Node {
    if node.attr("fill").is_some_and(|fill| fill.starts_with('#')) {
        node.set(ROLE, XOR)
    } else {
        node
    }
}

/// 짝이 맞는 XOR 묶음만 잘라 낸 그림으로 바꾼다. 짝이 없으면 요소를 그대로 둔다.
pub(super) fn finish(
    mut definitions: Vec<Node>,
    elements: Vec<Node>,
    clip_bounds: &mut BTreeMap<String, Rc<DeviceClip>>,
) -> (Vec<Node>, Vec<Node>) {
    let mut result = Vec::with_capacity(elements.len());
    let mut index = 0;
    while index < elements.len() {
        let Some(XorMask { bands, masks, end }) = XorMask::at(&elements, index) else {
            // 그림자 연산을 닫는 사각형과 다음 도형의 기울어진 띠들이 연속 XOR일 수 있다.
            // 이때만 앞 사각형을 그대로 두고 띠 묶음에서 한 번 더 짝을 확인한다.
            // 나머지는 통째로 넘겨 긴 묶음을 띠마다 다시 훑지 않는다.
            let mut run = run_length(&elements[index..], XOR).max(1);
            if run > 1
                && upright_box(&elements[index]).is_some()
                && slanted_stack(&elements[index + 1..index + run])
            {
                run = 1;
            }
            result.extend(
                elements[index..index + run]
                    .iter()
                    .map(|node| node.clone().without(ROLE)),
            );
            index += run;
            continue;
        };
        let (bands, masks) = (&elements[bands], &elements[masks]);
        let id = format!("rop_xor_clip{}", definitions.len());
        let mut clip = Node::new("clipPath")
            .set("id", &id)
            .set("clipPathUnits", "userSpaceOnUse");
        if let Some(outer) = bands[0].attr("clip-path") {
            // 원래 장치 클립은 교집합으로 남기고 표시 외곽 계산에도 같은 값을 준다.
            clip = clip.set("clip-path", outer);
            let bounds = outer
                .strip_prefix("url(#")
                .and_then(|value| value.strip_suffix(')'))
                .and_then(|value| clip_bounds.get(value))
                .cloned();
            if let Some(bounds) = bounds {
                clip_bounds.insert(id.clone(), bounds);
            }
        }
        for mask in masks {
            clip = clip.add(
                mask.clone()
                    .without(ROLE)
                    .without("id")
                    .without("clip-path")
                    .set("clip-rule", mask.attr("fill-rule").unwrap_or("nonzero")),
            );
        }
        definitions.push(clip);
        if !bands_cover(bands, masks) {
            // 띠가 닿지 않는 도형 안쪽에는 검정이 남는다.
            result.extend(masks.iter().map(|mask| mask.clone().without(ROLE)));
        }
        let url = url_string(&format!("#{id}"));
        // GDI는 띠 경계를 화소 단위로 나눈다. 경계를 흐리면 띠 사이로 아래 색이 비친다.
        result.extend(bands.iter().map(|band| {
            band.clone()
                .without(ROLE)
                .set("clip-path", &url)
                .set("shape-rendering", "crispEdges")
        }));
        index = end;
    }
    (definitions, result)
}

struct XorMask {
    bands: Range<usize>,
    masks: Range<usize>,
    end: usize,
}

impl XorMask {
    fn at(elements: &[Node], start: usize) -> Option<Self> {
        let count = run_length(&elements[start..], XOR);
        let bands = start..start + count;
        let masks = bands.end..bands.end + run_length(&elements[bands.end..], COPY);
        let end = masks.end + count;
        // 닫는 묶음 바로 뒤에 다음 그러데이션의 여는 묶음이 이어질 수 있다.
        if bands.is_empty() || masks.is_empty() || run_length(&elements[masks.end..], XOR) < count {
            return None;
        }
        let clip = elements[start].attr("clip-path");
        let valid = elements[start..end]
            .iter()
            .all(|node| node.attr("clip-path") == clip)
            && elements[masks.clone()]
                .iter()
                .all(|node| node.attr("fill") == Some("#000000"))
            && elements[bands.clone()]
                .iter()
                .zip(&elements[masks.end..end])
                .all(|(first, second)| first.paints_same_as(second))
            // 띠끼리 겹치면 겹친 곳의 색이 서로 XOR된 값이라 자르기만으로는 같지 않다.
            && (band_boxes(&elements[bands.clone()]).is_some()
                || slanted_stack(&elements[bands.clone()]));
        valid.then_some(Self { bands, masks, end })
    }
}

fn run_length(elements: &[Node], role: &str) -> usize {
    elements
        .iter()
        .take_while(|node| node.attr(ROLE) == Some(role))
        .count()
}

/// 같은 가로 구간 위에 차례로 그린 기울어진 띠는 외접 사각형이 서로 겹친다.
/// 양쪽 끝에서 높이가 같고 이전 아래 변과 다음 위 변이 일치하면 띠 내부는 겹치지 않는다.
/// 외접 사각형의 모서리까지 칠한 것은 아니므로 `bands_cover`에는 사용하지 않는다.
fn slanted_stack(bands: &[Node]) -> bool {
    let mut edge = None;
    let mut has_area = false;
    for band in bands {
        let Some(points) = polygon_points(band) else {
            return false;
        };
        let [a, b, c, d] = points[..] else {
            return false;
        };
        let height = d[1] - a[1];
        if !band.has_name("polygon")
            || a[0] >= b[0]
            || a[1] == b[1]
            || a[0] != d[0]
            || b[0] != c[0]
            || height < 0.0
            || height != c[1] - b[1]
            || edge.is_some_and(|previous| previous != [a, b])
        {
            return false;
        }
        edge = Some([d, c]);
        has_area |= height > 0.0;
    }
    has_area
}

/// 넓이가 있는 띠의 사각형을 준다. 축에 나란하지 않은 띠나 서로 겹치는 띠가 있으면 없다.
fn band_boxes(bands: &[Node]) -> Option<Vec<[f64; 4]>> {
    let mut boxes = bands.iter().map(upright_box).collect::<Option<Vec<_>>>()?;
    boxes.retain(|b| b[0] < b[2] && b[1] < b[3]);
    (!boxes.is_empty() && disjoint(&boxes)).then_some(boxes)
}

/// 넓이가 있는 사각형들이 변만 맞닿고 겹치지 않는지 왼쪽부터 훑어 확인한다.
fn disjoint(boxes: &[[f64; 4]]) -> bool {
    let mut starts: Vec<_> = (0..boxes.len()).collect();
    let mut ends = starts.clone();
    starts.sort_by(|&a, &b| boxes[a][0].total_cmp(&boxes[b][0]));
    ends.sort_by(|&a, &b| boxes[a][2].total_cmp(&boxes[b][2]));
    let mut ends = ends.into_iter().peekable();
    // 훑는 자리에 걸친 사각형의 위아래 구간. 서로 겹치지 않으므로 이웃만 보면 된다.
    let mut active: Vec<[f64; 2]> = Vec::new();
    for index in starts {
        let [left, top, _, bottom] = boxes[index];
        while let Some(done) = ends.next_if(|&done| boxes[done][2] <= left) {
            let at = active.partition_point(|span| span[0] < boxes[done][1]);
            active.remove(at);
        }
        let at = active.partition_point(|span| span[0] < top);
        if at > 0 && active[at - 1][1] > top || active.get(at).is_some_and(|next| next[0] < bottom)
        {
            return false;
        }
        active.insert(at, [top, bottom]);
    }
    true
}

/// 겹치지 않는 띠가 자기 외곽 사각형을 빈틈없이 채우고 도형이 그 안에 드는지 확인한다.
fn bands_cover(bands: &[Node], masks: &[Node]) -> bool {
    let Some(boxes) = band_boxes(bands) else {
        return false;
    };
    let outer = boxes.iter().fold(boxes[0], |o, b| {
        [
            o[0].min(b[0]),
            o[1].min(b[1]),
            o[2].max(b[2]),
            o[3].max(b[3]),
        ]
    });
    let area = |b: &[f64; 4]| (b[2] - b[0]) * (b[3] - b[1]);
    boxes.iter().map(area).sum::<f64>() == area(&outer)
        && masks.iter().all(|mask| {
            polygon_points(mask).is_some_and(|points| {
                points
                    .iter()
                    .all(|point| (0..2).all(|i| point[i] >= outer[i] && point[i] <= outer[i + 2]))
            })
        })
}

/// 축에 나란한 사각형이면 `[왼쪽, 위, 오른쪽, 아래]`를 준다.
fn upright_box(node: &Node) -> Option<[f64; 4]> {
    if node.has_name("rect") {
        let value = |name| node.attr(name)?.parse::<f64>().ok();
        let (x, y) = (value("x")?, value("y")?);
        return Some([x, y, x + value("width")?, y + value("height")?]);
    }
    let points = polygon_points(node)?;
    let [a, b, c, d] = points[..] else {
        return None;
    };
    let across = a[1] == b[1] && b[0] == c[0] && c[1] == d[1] && d[0] == a[0];
    let down = a[0] == b[0] && b[1] == c[1] && c[0] == d[0] && d[1] == a[1];
    (across || down).then(|| {
        [
            a[0].min(c[0]),
            a[1].min(c[1]),
            a[0].max(c[0]),
            a[1].max(c[1]),
        ]
    })
}

fn polygon_points(node: &Node) -> Option<Vec<[f64; 2]>> {
    node.attr("points")?
        .split_whitespace()
        .map(|point| {
            let (x, y) = point.split_once(',')?;
            Some([x.parse().ok()?, y.parse().ok()?])
        })
        .collect()
}
