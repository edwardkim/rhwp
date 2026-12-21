//! 그림·구역·표의 HWPX 전용 설정. 본문 태그와 이름이 같은 자식도 설정 안에서 소비한다.

use super::section::{decode_xml_general_ref, MAX_LIST_PARAM_DEPTH};
use super::utils::{attr_str, local_name, skip_element};
use super::HwpxError;
use crate::model::hwpx_property::HwpxProperty;
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

fn children(tag: &str) -> &'static [&'static str] {
    match tag {
        "hp:glow" => &["hp:effectsColor"],
        "hp:effectsColor" => &["hp:rgb", "hp:cmyk", "hp:scheme", "hp:system", "hp:effect"],
        "hp:reflection" => &["hp:skew", "hp:scale", "hp:alpha", "hp:pos"],
        "hp:presentation" => &["hc:fillBrush"],
        "hc:fillBrush" => &["hc:winBrush", "hc:gradation", "hc:imgBrush"],
        "hc:gradation" => &["hc:color"],
        "hc:imgBrush" => &["hc:img"],
        // 필드용 hp:parameters와 달리 부호 없는 수, 배열, 이진 항목도 있다.
        "hp:parameterset" | "hp:listParam" | "hp:arrayParam" => &[
            "hp:listParam",
            "hp:arrayParam",
            "hp:booleanParam",
            "hp:integerParam",
            "hp:unsignedintegerParam",
            "hp:floatParam",
            "hp:stringParam",
            "hp:bindataParam",
        ],
        _ => &[],
    }
}

pub(super) fn empty(tag: &'static str, start: &BytesStart<'_>) -> HwpxProperty {
    let mut attributes = Vec::new();
    for attr in start.attributes().flatten() {
        let name = attr.key.as_ref();
        // 네임스페이스는 출력 문서가 선언한다. 원문에서 임의의 접두사를 옮기지 않는다.
        if name == "xml:space"
            || (name != "xmlns"
                && name.starts_with(|ch: char| ch.is_ascii_alphabetic() || ch == '_')
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.')))
        {
            attributes.push((name.to_owned(), attr_str(&attr)));
        }
    }
    // XML 속성의 순서는 의미가 없으므로 저장 검증에서도 같은 순서로 비교한다.
    attributes.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    HwpxProperty {
        tag,
        attributes,
        value: String::new(),
        children: Vec::new(),
    }
}

pub(super) fn read(
    tag: &'static str,
    start: &BytesStart<'_>,
    reader: &mut Reader<&[u8]>,
) -> Result<HwpxProperty, HwpxError> {
    // 스택에 루트도 있으므로 #4436의 listParam 중첩 제한은 자식 목록부터 센다.
    let mut stack = vec![empty(tag, start)];
    let mut buf = Vec::new();
    loop {
        let parent = stack.last_mut().expect("root is open");
        let event = reader
            .read_event_into(&mut buf)
            .map_err(|e| HwpxError::XmlError(format!("{tag}: {e}")))?;
        match &event {
            Event::Start(e) | Event::Empty(e) => {
                let open = matches!(event, Event::Start(_));
                let name = e.name();
                let local = local_name(name.as_ref());
                if let Some(&child) = children(parent.tag)
                    .iter()
                    .find(|tag| local_name(**tag) == local)
                {
                    if matches!(child, "hp:listParam" | "hp:arrayParam")
                        && stack.len() > MAX_LIST_PARAM_DEPTH
                    {
                        return Err(HwpxError::XmlError(format!(
                            "parameterset nesting exceeds {MAX_LIST_PARAM_DEPTH} levels"
                        )));
                    }
                    let value = empty(child, e);
                    if open {
                        stack.push(value);
                    } else {
                        stack.last_mut().unwrap().children.push(value);
                    }
                } else if open {
                    skip_element(reader, local)?;
                }
            }
            Event::End(e) => {
                let closed = stack.pop().unwrap();
                if local_name(e.name().as_ref()) != local_name(closed.tag) {
                    return Err(HwpxError::XmlError(format!("unbalanced {tag}")));
                }
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(closed);
                } else {
                    return Ok(closed);
                }
            }
            Event::Text(t) if children(parent.tag).is_empty() => parent.value.push_str(t.as_ref()),
            Event::CData(t) if children(parent.tag).is_empty() => parent.value.push_str(t.as_ref()),
            Event::GeneralRef(r) if children(parent.tag).is_empty() => {
                parent.value.push_str(&decode_xml_general_ref(r))
            }
            Event::Eof => return Err(HwpxError::XmlError(format!("unterminated {tag}"))),
            _ => {}
        }
        buf.clear();
    }
}
