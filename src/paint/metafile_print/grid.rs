//! WMFC의 반복 수평 눈금은 인쇄 시 같은 폭의 펜으로 그린다.
//! 원본 SVG의 벡터 펜은 보존하고 래스터 소비 단계에서만 최소 1픽셀을 적용한다.
use super::{device_stroke::line_points, xml};
use std::collections::{HashMap, HashSet};

pub(super) const MARK: &str = "data-rhwp-wmf-grid";

pub(super) fn lines(root: roxmltree::Node<'_, '_>) -> HashSet<roxmltree::NodeId> {
    let mut groups = HashMap::<_, Vec<_>>::new();
    for node in root.children().filter(|v| v.is_element()) {
        let Some([a, b]) = line_points(node) else {
            continue;
        };
        let Some(color) = node
            .attribute("stroke")
            .filter(|v| v.len() == 7 && v.starts_with('#'))
        else {
            continue;
        };
        let Some(width) = xml::number(node, "stroke-width") else {
            continue;
        };
        if a[1] != b[1]
            || width <= 0.0
            || node.has_attribute("transform")
            || node.attribute("stroke-dasharray") != Some("none")
            || node.attribute("stroke-opacity") != Some("1.00")
            || node.attribute("fill") != Some("none")
        {
            continue;
        }
        let key = (
            a[0].min(b[0]).to_bits(),
            a[0].max(b[0]).to_bits(),
            width.to_bits(),
            color,
        );
        groups.entry(key).or_default().push((a[1], node.id()));
    }
    let mut result = HashSet::new();
    for mut rows in groups.into_values().filter(|r| r.len() >= 3) {
        rows.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        // 정수 WMF 좌표로 반올림한 연속 구간의 간격은 최대 한 단위 다르다.
        for w in rows.windows(3) {
            let l = w[1].0 - w[0].0;
            let r = w[2].0 - w[1].0;
            if l.min(r) > 1.0 && (l - r).abs() <= 1.0 {
                result.extend(w.iter().map(|p| p.1));
            }
        }
    }
    result
}

#[cfg(any(feature = "native-skia", target_arch = "wasm32"))]
pub(crate) fn raster_grid(data: &[u8], height: f64) -> Option<Vec<u8>> {
    if !height.is_finite()
        || height <= 0.0
        || data.len() > xml::MAX_SVG_BYTES
        || !data.starts_with(b"<svg")
    {
        return None;
    }
    let source = std::str::from_utf8(data).ok()?;
    if !source.split_once('>')?.0.contains(MARK) {
        return None;
    }
    let doc = roxmltree::Document::parse(source).ok()?;
    let root = doc.root_element();
    let unit = xml::number(root, "height")? / height;
    if !unit.is_finite() || unit <= 0.0 {
        return None;
    }
    let mut edits = Vec::new();
    for n in root.children().filter(|n| n.attribute(MARK) == Some("1")) {
        let pen = xml::number(n, "stroke-width")?;
        if pen > 0.0 && pen < unit {
            edits.extend(xml::attributes(
                source,
                n,
                &[("stroke-width", unit.to_string())],
            )?);
        }
    }
    if edits.is_empty() {
        return None;
    }
    Some(xml::apply(source, edits)?.into_bytes())
}
