use super::{Node, NodeType};
use std::collections::BTreeMap;

/// 이보다 적은 그림은 레코드마다 요소를 하나씩 둔 채로도 출력 장치의 SVG 한도 안에 든다.
const SEPARATE_ELEMENTS: usize = 65_536;

/// 레코드가 아주 많은 그림에서 같은 펜으로 잇달아 그은 선을 경로 하나로 잇는다.
///
/// 지도처럼 꺾은선이 수십만 개인 WMF는 선마다 같은 펜 속성을 되풀이해 SVG가 출력 장치의
/// 한도(32 MiB)를 넘고, 그러면 그림 전체가 빠진다(문서 #641 37쪽: 꺾은선 336,437개, 71 MB).
/// 부분 경로는 저마다 새 시작점과 점선 위상을 가지므로 선의 모양과 그리는 순서가 그대로다.
/// 겹친 자리의 농도가 달라지는 반투명 선은 잇지 않는다.
pub(in crate::wmf::converter::svg) fn join_repeated_outlines(elements: Vec<Node>) -> Vec<Node> {
    if elements.len() <= SEPARATE_ELEMENTS {
        return elements;
    }
    let mut joined: Vec<Node> = Vec::new();
    for element in elements {
        if let Some(previous) = joined.last_mut() {
            if is_opaque_outline(previous)
                && is_opaque_outline(&element)
                && pen(previous).eq(pen(&element))
            {
                if let (Some(path), Some(next)) = (previous.attrs.get_mut("d"), element.attr("d")) {
                    path.push(' ');
                    path.push_str(next);
                    continue;
                }
            }
        }
        joined.push(element);
    }
    joined
}

fn is_opaque_outline(node: &Node) -> bool {
    matches!(&node.typ, NodeType::Node(name) if name == "path")
        && node.inner.is_empty()
        && node.attr("fill") == Some("none")
        && ["stroke-opacity", "opacity"].iter().all(|name| {
            node.attr(name)
                .is_none_or(|value| value.parse::<f64>().is_ok_and(|value| value >= 1.0))
        })
}

fn pen(node: &Node) -> impl Iterator<Item = (&String, &String)> {
    let attrs: &BTreeMap<String, String> = &node.attrs;
    attrs
        .iter()
        .filter(|(name, _)| !matches!(name.as_str(), "d" | "id"))
}
