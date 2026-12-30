//! 얇은 직교 WMF 펜의 원본 장치 좌표와 출력 픽셀 피복률을 분리한다.

use super::{device_stroke, frame::Frame, xml};

pub(super) const ATTRIBUTE: &str = "data-rhwp-print-wmf-pen";

pub(super) fn prepare(data: &[u8], frame: Frame, viewport: (f64, f64)) -> Option<Vec<u8>> {
    let (origin, scale, unit) = frame.a4_pen_frame(viewport)?;
    let source = std::str::from_utf8(data).ok()?;
    let parsed = roxmltree::Document::parse(source).ok()?;
    let root = parsed.root_element();
    let mut edits = Vec::new();
    let grids = super::grid::lines(root);
    for node in root.children().filter(|n| n.is_element()) {
        if node.attribute("fill") != Some("none")
            || node.attribute("stroke-dasharray") != Some("none")
            || node.attribute("stroke-opacity") != Some("1.00")
            || node.has_attribute("transform")
        {
            continue;
        }
        let Some(width) = xml::number(node, "stroke-width") else {
            continue;
        };
        let device_width = (width * scale[0].min(scale[1])).round();
        if !(1.0..=6.0).contains(&device_width) {
            continue;
        }
        let (ring, [a, b]) = if let Some(points) = device_stroke::line_points(node) {
            (false, points)
        } else if let Some(points) = device_stroke::rectangle_corners(node) {
            (true, points)
        } else {
            continue;
        };
        let x = |value: f64| (origin[0] + value * scale[0]).round() * unit[0];
        let y = |value: f64| (origin[1] + value * scale[1]).round() * unit[1];
        let [left, top, right, bottom] = [
            x(a[0].min(b[0])),
            y(a[1].min(b[1])),
            x(a[0].max(b[0])),
            y(a[1].max(b[1])),
        ];
        // 장치 격자에서 길이나 넓이가 사라진 획은 피복률로 나눌 상자가 없다. 표시하지 않고 원래
        // 획으로 두어야 한 점짜리 선 하나가 차트 전체의 재생을 막지 않는다(문서 이슈 #165 3쪽).
        if (ring && (left >= right || top >= bottom))
            || (!ring && (left == right) == (top == bottom))
        {
            continue;
        }
        let width =
            frame.layout_dpi() * device_width / crate::renderer::print_picture_pen::DEVICE_DPI;
        let kind = if grids.contains(&node.id()) {
            2
        } else {
            u8::from(ring)
        };
        edits.extend(xml::attributes(
            source,
            node,
            &[(
                ATTRIBUTE,
                format!("{left} {top} {right} {bottom} {width} {kind}"),
            )],
        )?);
    }
    if edits.is_empty() {
        return None;
    }
    Some(xml::apply(source, edits)?.into_bytes())
}

#[cfg(any(feature = "native-skia", target_arch = "wasm32"))]
pub(super) fn sampled_path(
    node: roxmltree::Node<'_, '_>,
    marker: &str,
    page: [f64; 4],
    root: [f64; 4],
) -> Option<String> {
    use std::fmt::Write;

    let [left, top, right, bottom, width, ring] = xml::numbers::<6>(marker)?;
    // 인쇄본의 0.32px 펜도 래스터에서는 한 픽셀 폭으로 그려진다(문서 이슈 #165 3쪽 차트).
    let (dx, dy) = (
        (width * page[0]).max(1.0) / 2.0,
        (width * page[1]).max(1.0) / 2.0,
    );
    let (left, right) = (left * page[0] + page[2], right * page[0] + page[2]);
    let (top, bottom) = (top * page[1] + page[3], bottom * page[1] + page[3]);
    let (outer, inner) = if ring == 1.0 && left < right && top < bottom {
        // 펜 폭보다 좁은 상자는 안쪽이 남지 않는다.
        let hollow = right - left > 2.0 * dx && bottom - top > 2.0 * dy;
        (
            [left - dx, top - dy, right + dx, bottom + dy],
            hollow.then_some([left + dx, top + dy, right - dx, bottom - dy]),
        )
    } else if ring == 0.0 && left == right && top < bottom {
        ([left - dx, top, right + dx, bottom], None)
    } else if (ring == 0.0 || ring == 2.0) && top == bottom && left < right {
        let dy = if ring == 2.0 { dy.max(0.5) } else { dy };
        ([left, top - dy, right, bottom + dy], None)
    } else {
        return None;
    };

    let total_coverage = |rect: [f64; 4], x0: f64, y0: f64, x1: f64, y1: f64| {
        (rect[2].min(x1) - rect[0].max(x0)).max(0.0) * (rect[3].min(y1) - rect[1].max(y0)).max(0.0)
    };
    // 바깥·안쪽 경계가 포함된 픽셀에서만 alpha가 다르다. 전체 길이를
    // 매 픽셀로 풀지 않고 같은 피복률을 갖는 연속 구간으로 그린다.
    let stops = |a: f64, b: f64, inside: Option<(f64, f64)>| {
        let mut values = vec![a.floor(), a.ceil(), b.floor(), b.ceil()];
        if let Some((l, r)) = inside {
            values.extend([l.floor(), l.ceil(), r.floor(), r.ceil()]);
        }
        values.sort_by(f64::total_cmp);
        values.dedup();
        values
    };
    let xs = stops(outer[0], outer[2], inner.map(|i| (i[0], i[2])));
    let ys = stops(outer[1], outer[3], inner.map(|i| (i[1], i[3])));
    let fill = quick_xml::escape::escape(node.attribute("stroke")?);
    // 한 픽셀로 넓힌 펜의 바깥 절반을 원본 폭에 맞춘 클립이 다시 자르지 않게 한다.
    // 중심선이 클립 안에 온전히 들면 잘릴 원본 선분은 없다.
    let widened = width * page[0] < 1.0 || width * page[1] < 1.0;
    let clip = node
        .attribute("clip-path")
        .filter(|clip| !(widened && clip_contains_center_line(node, clip)))
        .unwrap_or("none");
    let clip = quick_xml::escape::escape(clip);
    let id = quick_xml::escape::escape(node.attribute("id")?);
    let mut result = format!("<g id=\"{id}\" clip-path=\"{clip}\" fill=\"{fill}\">");
    for py in ys.windows(2) {
        for px in xs.windows(2) {
            let w = px[1] - px[0];
            let h = py[1] - py[0];
            let area = |rect| total_coverage(rect, px[0], py[0], px[1], py[1]);
            let opacity = ((area(outer) - inner.map_or(0.0, area)) / (w * h)).clamp(0.0, 1.0);
            if opacity > 0.0 {
                let (x, y) = ((px[0] - root[2]) / root[0], (py[0] - root[3]) / root[1]);
                let (w, h) = (w / root[0], h / root[1]);
                write!(result, "<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" fill-opacity=\"{opacity}\"/>").ok()?;
            }
        }
    }
    result.push_str("</g>");
    Some(result)
}

#[cfg(any(feature = "native-skia", target_arch = "wasm32"))]
fn clip_contains_center_line(node: roxmltree::Node<'_, '_>, clip: &str) -> bool {
    let Some([a, b]) =
        device_stroke::line_points(node).or_else(|| device_stroke::rectangle_corners(node))
    else {
        return false;
    };
    let Some(id) = clip
        .strip_prefix("url(#")
        .and_then(|rest| rest.strip_suffix(')'))
    else {
        return false;
    };
    let Some(rect) = node
        .document()
        .descendants()
        .find(|item| item.has_tag_name("clipPath") && item.attribute("id") == Some(id))
        .and_then(|item| {
            let mut children = item.children().filter(|child| child.is_element());
            children.next().filter(|_| children.next().is_none())
        })
        .filter(|item| item.has_tag_name("rect") && !item.has_attribute("transform"))
    else {
        return false;
    };
    let (Some(x), Some(y), Some(width), Some(height)) = (
        xml::number(rect, "x"),
        xml::number(rect, "y"),
        xml::number(rect, "width"),
        xml::number(rect, "height"),
    ) else {
        return false;
    };
    // 테두리 다각형은 클립의 끝 단위보다 한 단위 바깥에 놓일 수 있다. 펜 폭의 절반까지는
    // 같은 선으로 본다(클립 3..11059, 다각형 3..11060).
    let half = xml::number(node, "stroke-width").unwrap_or(0.0) / 2.0;
    [a, b].iter().all(|point| {
        (x - half..=x + width + half).contains(&point[0])
            && (y - half..=y + height + half).contains(&point[1])
    })
}
