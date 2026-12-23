//! 기존 2차원 차트의 종류 변환 (#10687).
//!
//! 렌더링 모델은 서식과 참조를 모두 보존하지 않는다. 원본 XML의 도표와 두 축에서
//! 종류별로 달라지는 부분만 교체한다. 한컴 2020의 변환 결과와 대조한 범위는
//! mydocs/working/task_m100_10687_stage1.md를 참고한다.

use roxmltree::{Document, Node};
use serde::{Deserialize, Serialize};
use std::ops::Range;

const NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Kind {
    Column,
    Bar,
    Line,
}

impl Kind {
    fn plot(self) -> &'static str {
        match self {
            Self::Line => "lineChart",
            _ => "barChart",
        }
    }

    fn positions(self) -> (&'static str, &'static str) {
        if self == Self::Bar {
            ("l", "b")
        } else {
            ("b", "l")
        }
    }
}

type Element<'a> = Node<'a, 'a>;

fn child<'a>(parent: Element<'a>, name: &str) -> Option<Element<'a>> {
    let mut matches = parent.children().filter(|n| n.has_tag_name((NS, name)));
    let node = matches.next()?;
    matches.next().is_none().then_some(node)
}

fn val<'a>(node: Element<'a>, name: &str) -> Option<&'a str> {
    child(node, name)?.attribute("val")
}

fn elements_allowed(node: Element<'_>, names: &[&str]) -> bool {
    node.children()
        .filter(Node::is_element)
        .all(|n| n.tag_name().namespace() == Some(NS) && names.contains(&n.tag_name().name()))
}

struct Layout<'a> {
    kind: Kind,
    plot: Element<'a>,
    cat: Element<'a>,
    value: Element<'a>,
}

impl<'a> Layout<'a> {
    fn read(doc: &'a Document<'_>) -> Option<Self> {
        let root = doc.root_element();
        if !root.has_tag_name((NS, "chartSpace")) {
            return None;
        }
        let area = child(child(root, "chart")?, "plotArea")?;
        // 보조 축과 복합 차트는 한 plot만 바꿔서는 계열의 의미를 보존할 수 없다.
        if !elements_allowed(
            area,
            &[
                "layout",
                "barChart",
                "lineChart",
                "catAx",
                "valAx",
                "dTable",
                "spPr",
                "extLst",
            ],
        ) {
            return None;
        }
        let mut plots = area
            .children()
            .filter(|n| n.is_element() && n.tag_name().name().ends_with("Chart"));
        let plot = plots.next()?;
        if plots.next().is_some() {
            return None;
        }
        let kind = match (
            plot.tag_name().name(),
            val(plot, "grouping")?,
            val(plot, "barDir"),
        ) {
            ("barChart", "clustered", Some("col")) => Kind::Column,
            ("barChart", "clustered", Some("bar")) => Kind::Bar,
            ("lineChart", "standard", None) => Kind::Line,
            _ => return None,
        };
        let cat = child(area, "catAx")?;
        let value = child(area, "valAx")?;
        let cat_id = val(cat, "axId")?.parse::<u32>().ok()?;
        let val_id = val(value, "axId")?.parse::<u32>().ok()?;
        let ids = plot
            .children()
            .filter(|n| n.has_tag_name((NS, "axId")))
            .map(|n| n.attribute("val")?.parse::<u32>().ok())
            .collect::<Option<Vec<_>>>()?;
        if cat_id == val_id
            || !(ids == [cat_id, val_id] || ids == [val_id, cat_id])
            || val(cat, "crossAx")?.parse::<u32>().ok()? != val_id
            || val(value, "crossAx")?.parse::<u32>().ok()? != cat_id
            || !matches!(
                (val(cat, "axPos")?, val(value, "axPos")?),
                ("l", "b") | ("b", "l")
            )
        {
            return None;
        }
        // 변환 시 버려질 수 있는 별도 표식·평활선·음수 색 반전·사용자 간격 등은 거부한다.
        let allowed = match kind {
            Kind::Line => &[
                "grouping",
                "varyColors",
                "ser",
                "dLbls",
                "marker",
                "smooth",
                "axId",
            ][..],
            _ => &[
                "barDir",
                "grouping",
                "varyColors",
                "ser",
                "dLbls",
                "gapWidth",
                "overlap",
                "axId",
            ][..],
        };
        if !elements_allowed(plot, allowed) {
            return None;
        }
        for node in plot.children().filter(Node::is_element) {
            match node.tag_name().name() {
                "ser" if !compatible_series(node, kind) => return None,
                "smooth" if !off(node) => return None,
                "gapWidth" if !matches!(node.attribute("val"), Some("150" | "150%")) => {
                    return None
                }
                "overlap" if !matches!(node.attribute("val"), Some("0" | "0%")) => return None,
                _ => {}
            }
        }
        if !plot.children().any(|n| n.has_tag_name((NS, "ser"))) {
            return None;
        }
        Some(Self {
            kind,
            plot,
            cat,
            value,
        })
    }
}

fn off(node: Element<'_>) -> bool {
    matches!(node.attribute("val"), Some("0" | "false" | "off"))
}

fn compatible_series(ser: Element<'_>, kind: Kind) -> bool {
    let allowed = match kind {
        Kind::Line => &[
            "idx", "order", "tx", "spPr", "marker", "dLbls", "cat", "val", "smooth",
        ][..],
        _ => &[
            "idx",
            "order",
            "tx",
            "spPr",
            "invertIfNegative",
            "dLbls",
            "cat",
            "val",
        ][..],
    };
    elements_allowed(ser, allowed)
        && child(ser, "val").is_some()
        && ser
            .children()
            .filter(Node::is_element)
            .all(|n| match n.tag_name().name() {
                "invertIfNegative" | "smooth" => off(n),
                "marker" => {
                    elements_allowed(n, &["symbol", "size"]) && val(n, "symbol") == Some("none")
                }
                _ => true,
            })
}

pub(super) fn kind(xml: &[u8]) -> Option<Kind> {
    let doc = Document::parse(std::str::from_utf8(xml).ok()?).ok()?;
    Layout::read(&doc).map(|layout| layout.kind)
}

fn attribute(node: Element<'_>, name: &str) -> Option<Range<usize>> {
    Some(child(node, name)?.attribute_node("val")?.range_value())
}

/// B1·B2 패치가 끝난 바이트에서 다시 위치를 구한다. HWPX의 두 사본은 서로 다른
/// 바이트 구간과 접두어를 가질 수 있으므로 각 사본의 XML에 따로 적용한다.
pub(super) fn convert(xml: &[u8], from: Kind, to: Kind) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(xml).ok()?;
    let doc = Document::parse(text).ok()?;
    let Layout {
        kind,
        plot,
        cat,
        value,
    } = Layout::read(&doc)?;
    if kind != from {
        return None;
    }
    let (cat_pos, val_pos) = to.positions();
    let mut changes = vec![
        (attribute(cat, "axPos")?, cat_pos.to_owned()),
        (attribute(value, "axPos")?, val_pos.to_owned()),
    ];
    if from.plot() == to.plot() {
        changes.push((
            attribute(plot, "barDir")?,
            if to == Kind::Bar { "bar" } else { "col" }.to_owned(),
        ));
    } else {
        // ISO/IEC 29500-1 A.5.1 CT_BarChart/CT_LineChart 및 CT_BarSer/CT_LineSer 순서.
        let prefix = plot
            .lookup_prefix(NS)
            .map_or(String::new(), |p| format!("{p}:"));
        let q = |s: &str| s.replace("c:", &prefix);
        let start = plot.range().start;
        let end = plot.range().end;
        let tag = text[start + 1..end]
            .split(['>', ' ', '\t', '\n', '\r'])
            .next()?;
        let local = tag.strip_suffix(from.plot())?;
        let name_start = start + 1 + local.len();
        let close = start + text[start..end].rfind("</")?;
        let close_start = close + 2 + local.len();
        for i in [name_start, close_start] {
            changes.push((i..i + from.plot().len(), to.plot().to_owned()));
        }
        let group = child(plot, "grouping")?;
        let line = to == Kind::Line;
        if line {
            changes.push((child(plot, "barDir")?.range(), String::new()));
        } else {
            let at = group.range().start;
            let dir = if to == Kind::Bar { "bar" } else { "col" };
            changes.push((at..at, q(&format!(r#"<c:barDir val="{dir}"/>"#))));
        }
        changes.push((
            attribute(plot, "grouping")?,
            if line { "standard" } else { "clustered" }.to_owned(),
        ));
        for n in plot.children().filter(Node::is_element) {
            match n.tag_name().name() {
                "gapWidth" | "overlap" | "marker" | "smooth" => {
                    changes.push((n.range(), String::new()))
                }
                "ser" => {
                    if n.lookup_namespace_uri(plot.lookup_prefix(NS)) != Some(NS) {
                        return None;
                    }
                    let mut at = None;
                    for p in n.children().filter(Node::is_element) {
                        match p.tag_name().name() {
                            "marker" | "smooth" | "invertIfNegative" => {
                                changes.push((p.range(), String::new()))
                            }
                            "dLbls" | "cat" | "val" if at.is_none() => at = Some(p.range().start),
                            _ => {}
                        }
                    }
                    let at = at?;
                    let style = if line {
                        r#"<c:marker><c:symbol val="none"/><c:size val="7"/></c:marker>"#
                    } else {
                        r#"<c:invertIfNegative val="0"/>"#
                    };
                    changes.push((at..at, q(style)));
                    if line {
                        let end = child(n, "val")?.range().end;
                        changes.push((end..end, q(r#"<c:smooth val="0"/>"#)));
                    }
                }
                _ => {}
            }
        }
        let at = plot
            .children()
            .find(|n| n.has_tag_name((NS, "axId")))?
            .range()
            .start;
        let style = if line {
            r#"<c:marker val="1"/><c:smooth val="0"/>"#
        } else {
            r#"<c:gapWidth val="150"/><c:overlap val="0"/>"#
        };
        changes.push((at..at, q(style)));
    }
    changes.sort_by_key(|(r, _)| (r.start, r.end));
    let mut out = Vec::with_capacity(xml.len());
    let mut cursor = 0;
    for (range, replacement) in changes {
        out.extend_from_slice(xml.get(cursor..range.start)?);
        out.extend_from_slice(replacement.as_bytes());
        cursor = range.end;
    }
    out.extend_from_slice(&xml[cursor..]);
    let result = Document::parse(std::str::from_utf8(&out).ok()?).ok()?;
    let checked = Layout::read(&result)?;
    (checked.kind == to
        && val(checked.cat, "axPos") == Some(cat_pos)
        && val(checked.value, "axPos") == Some(val_pos))
    .then_some(out)
}
