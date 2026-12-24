//! 원문 XML로 보관한 묶음 자식에 묶음의 크기 변경과 재묶기를 반영한다.

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, Writer};

use crate::model::shape::{GroupShape, PreservedGroupChild, ShapeComponentAttr};
use crate::parser::hwpx::section::parse_rendering_info;
use crate::serializer::hwpx::shape::write_rendering_info;

/// 이 묶음이 직접 가진 원문 자식을 같은 배율로 늘리거나 줄인다. 다른 자식처럼 렌더링 행렬,
/// 현재 크기, 회전 중심이 함께 바뀐다.
pub(super) fn scale(
    children: &mut [PreservedGroupChild],
    (kx, ky): (f64, f64),
    scale_rendering: impl Fn(&mut ShapeComponentAttr),
) {
    for child in children {
        rewrite(&mut child.xml, (kx, ky), 0, &scale_rendering);
    }
}

/// 묶음을 다시 묶을 때 원문 자식의 단계를 하나 올리고 행렬을 `place`로 옮긴다.
pub(super) fn nest(group: &mut GroupShape, place: impl Fn(&mut ShapeComponentAttr)) {
    for child in &mut group.preserved_children {
        rewrite(&mut child.xml, (1.0, 1.0), 1, &place);
    }
}

/// 원문은 문서를 열 때 이미 한 번 해석된 요소다. 그래도 읽지 못하면 원문을 그대로 둔다.
fn rewrite(
    xml: &mut String,
    factor: (f64, f64),
    level_step: u16,
    edit: impl Fn(&mut ShapeComponentAttr),
) {
    if let Some(changed) = rewritten(xml, factor, level_step, edit) {
        *xml = changed;
    }
}

fn rewritten(
    xml: &str,
    (kx, ky): (f64, f64),
    level_step: u16,
    edit: impl Fn(&mut ShapeComponentAttr),
) -> Option<String> {
    let scaled = |value: &str, k: f64| {
        let value: f64 = value.parse().ok()?;
        Some(((value * k) as i64).to_string())
    };
    let mut reader = Reader::from_str(xml);
    let mut writer = Writer::new(Vec::new());
    let mut attr = ShapeComponentAttr::default();
    let mut depth = 0usize;
    loop {
        let event = reader.read_event().ok()?;
        let event = match event {
            Event::Eof => break,
            Event::Start(tag) if depth == 1 && tag.local_name().as_ref() == "renderingInfo" => {
                parse_rendering_info(&mut reader, &mut attr).ok()?;
                edit(&mut attr);
                write_rendering_info(&mut writer, &attr).ok()?;
                continue;
            }
            Event::Start(tag) if depth <= 1 => Event::Start(edit_tag(
                tag,
                depth,
                level_step,
                &mut attr,
                (kx, ky),
                scaled,
            )?),
            Event::Empty(tag) if depth <= 1 => Event::Empty(edit_tag(
                tag,
                depth,
                level_step,
                &mut attr,
                (kx, ky),
                scaled,
            )?),
            other => other,
        };
        match event {
            Event::Start(_) => depth += 1,
            Event::End(_) => depth = depth.checked_sub(1)?,
            _ => {}
        }
        writer.write_event(event).ok()?;
    }
    String::from_utf8(writer.into_inner()).ok()
}

/// 요소 자신의 `groupLevel`과 직속 `curSz`·`rotationInfo`의 값을 바꾼다.
fn edit_tag<'a>(
    tag: BytesStart<'a>,
    depth: usize,
    level_step: u16,
    attr: &mut ShapeComponentAttr,
    (kx, ky): (f64, f64),
    scaled: impl Fn(&str, f64) -> Option<String>,
) -> Option<BytesStart<'a>> {
    let local = tag.local_name().as_ref().to_owned();
    let mut out = tag.to_owned();
    out.clear_attributes();
    for a in tag.attributes() {
        let a = a.ok()?;
        let key = a.key.as_ref();
        let raw: &str = a.value.as_ref();
        let value = match (depth, local.as_str(), key) {
            (0, _, "groupLevel") => {
                attr.group_level = raw.parse().ok()?;
                (attr.group_level + level_step).to_string()
            }
            (1, "curSz", "width") | (1, "rotationInfo", "centerX") => scaled(raw, kx)?,
            (1, "curSz", "height") | (1, "rotationInfo", "centerY") => scaled(raw, ky)?,
            _ => raw.to_owned(),
        };
        out.push_attribute(quick_xml::events::attributes::Attribute {
            key: a.key,
            value: value.into(),
        });
    }
    Some(out)
}
