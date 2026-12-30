//! Bounded static SVG image admission, matching the browser image resource gate.
//! This is not the (narrower) font SVG path contract or a generic RawSvg replay.

use quick_xml::{events::Event, Reader};

use super::{CanvasKitEncodedImageFormat, CanvasKitEncodedImageHeader};

pub(super) fn parse_header(bytes: &[u8]) -> Option<CanvasKitEncodedImageHeader> {
    if bytes.len() > 4 * 1024 * 1024 {
        return None;
    }
    let source = std::str::from_utf8(bytes)
        .ok()?
        .trim_start_matches('\u{feff}');
    let mut reader = Reader::from_str(source);
    reader.config_mut().check_comments = true;
    let mut depth = 0usize;
    let mut style_depth = 0usize;
    let mut elements = 0usize;
    let mut tspan_depth = None;
    let mut tiles = 0;
    let mut bitmaps = 0;
    let mut dimensions = None;
    let mut closed = false;
    loop {
        let event = reader.read_event().ok()?;
        let empty = matches!(&event, Event::Empty(_));
        match event {
            Event::Start(element) | Event::Empty(element) => {
                elements += 1;
                if closed || elements > 4096 || depth >= 64 {
                    return None;
                }
                let qualified_name = element.name();
                let name = qualified_name.as_ref().rsplit(':').next()?;
                let lower_name = name.to_ascii_lowercase();
                // WMF의 8×8 무늬와 잘라낸 RGBA 차트 비트맵만 허용한다. 다른 image와
                // 중첩 SVG에 일반 그림 디코더를 재귀 호출하지 않는다.
                if name == "image" && !empty && depth > 0 && style_depth == 0 {
                    if is_brush_tile(element.as_ref()) {
                        tiles += 1;
                        if tiles > 64 {
                            return None;
                        }
                    } else {
                        bitmaps += 1;
                        if bitmaps > 8 || !is_chart_bitmap(element.as_ref()) {
                            return None;
                        }
                    }
                    depth += 1;
                    continue;
                }
                if matches!(
                    lower_name.as_str(),
                    "script" | "set" | "foreignobject" | "image" | "feimage"
                ) || lower_name.starts_with("animate")
                {
                    return None;
                }
                let root = depth == 0;
                if root && (name != "svg" || dimensions.is_some()) {
                    return None;
                }
                let mut width = None;
                let mut height = None;
                let mut view_box = None;
                for attribute in element.attributes() {
                    let attribute = attribute.ok()?;
                    let key = attribute.key.as_ref();
                    let local_key = key.rsplit(':').next()?.to_ascii_lowercase();
                    // WMF 글꼴 목록의 따옴표만 예외로 한다. CSS와 URI의
                    // 숫자 참조, 일반 속성의 엔티티는 계속 차단한다.
                    if attribute.value.contains('&')
                        && !(name == "text"
                            && key == "font-family"
                            && !attribute.value.replace("&apos;", "").contains('&'))
                    {
                        return None;
                    }
                    let value = quick_xml::escape::unescape(attribute.value.as_ref()).ok()?;
                    if local_key.starts_with("on")
                        || (local_key == "href" && !value.trim().starts_with('#'))
                        || key == "xml:base"
                        || !static_css_value(&value)
                    {
                        return None;
                    }
                    if root {
                        match key {
                            "width" => width = parse_length(&value)?,
                            "height" => height = parse_length(&value)?,
                            "viewBox" => {
                                let values = value
                                    .split(|c: char| c.is_ascii_whitespace() || c == ',')
                                    .filter(|part| !part.is_empty())
                                    .take(5)
                                    .map(str::parse::<f64>)
                                    .collect::<Result<Vec<_>, _>>()
                                    .ok()?;
                                if values.len() != 4
                                    || values.iter().any(|value| !value.is_finite())
                                    || values[2] <= 0.0
                                    || values[3] <= 0.0
                                {
                                    return None;
                                }
                                view_box = Some((values[2], values[3]));
                            }
                            _ => {}
                        }
                    }
                }
                if root {
                    dimensions = Some(resolve_dimensions(width, height, view_box)?);
                }
                if empty {
                    closed = root;
                } else {
                    depth += 1;
                    if name == "tspan" && style_depth == 0 {
                        tspan_depth = Some(depth);
                    }
                    if lower_name == "style" {
                        style_depth += 1;
                    }
                }
            }
            Event::End(element) => {
                if element
                    .name()
                    .as_ref()
                    .rsplit(':')
                    .next()?
                    .eq_ignore_ascii_case("style")
                {
                    style_depth = style_depth.checked_sub(1)?;
                }
                if tspan_depth == Some(depth) {
                    tspan_depth = None;
                }
                depth = depth.checked_sub(1)?;
                closed = depth == 0;
            }
            Event::Text(text) => {
                let text = quick_xml::escape::unescape(text.as_ref()).ok()?;
                if (depth == 0 && !text.trim().is_empty()) || !static_css_value(&text) {
                    return None;
                }
            }
            Event::CData(text) => {
                if depth == 0 || !static_css_value(text.as_ref()) {
                    return None;
                }
            }
            Event::Comment(comment) => {
                // Browser admission rejects XML comments inside CSS rather
                // than changing the tokens scanned for external resources.
                if style_depth != 0
                    || comment.as_ref().chars().any(|character| {
                        matches!(character, '\u{0}'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}')
                    })
                {
                    return None;
                }
            }
            Event::GeneralRef(entity)
                if tspan_depth == Some(depth) && matches!(entity.as_ref(), "amp" | "lt" | "gt") => {
            }
            Event::DocType(_) | Event::GeneralRef(_) | Event::PI(_) => return None,
            Event::Decl(_) if elements != 0 => return None,
            Event::Eof => break,
            Event::Decl(_) => {}
        }
    }
    if depth != 0 || !closed {
        return None;
    }
    let (width, height) = dimensions?;
    Some(CanvasKitEncodedImageHeader {
        format: CanvasKitEncodedImageFormat::Svg,
        width,
        height,
    })
}

// Reject CSS escapes/comments rather than attempting a second CSS parser. Only
// fragment-local url() references are admitted; no fetches or stylesheet imports.
fn static_css_value(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    if lower.contains('\\') || lower.contains("/*") || lower.contains('@') || lower.contains('&') {
        return false;
    }
    let mut rest = lower.as_str();
    while let Some(offset) = rest.find("url(") {
        rest = &rest[offset + 4..];
        let Some(end) = rest.find(')') else {
            return false;
        };
        let target = rest[..end].trim().trim_matches(['\'', '"']);
        if !target.starts_with('#') {
            return false;
        }
        rest = &rest[end + 1..];
    }
    true
}

fn parse_length(value: &str) -> Option<Option<f64>> {
    let value = value.trim().to_ascii_lowercase();
    if value == "auto" {
        return Some(None);
    }
    for (suffix, scale) in [
        ("px", 1.0),
        ("pt", 96.0 / 72.0),
        ("pc", 16.0),
        ("in", 96.0),
        ("cm", 96.0 / 2.54),
        ("mm", 96.0 / 25.4),
        ("q", 96.0 / 101.6),
        ("%", 0.0),
        ("", 1.0),
    ] {
        if let Some(number) = value.strip_suffix(suffix) {
            let Ok(number) = number.parse::<f64>() else {
                continue;
            };
            if !number.is_finite() || number <= 0.0 {
                return None;
            }
            return Some((scale != 0.0).then_some(number * scale));
        }
    }
    None
}

fn resolve_dimensions(
    width: Option<f64>,
    height: Option<f64>,
    view_box: Option<(f64, f64)>,
) -> Option<(u32, u32)> {
    let (width, height) = match (width, height, view_box) {
        (Some(width), Some(height), _) => (width, height),
        (Some(width), None, Some((vw, vh))) => (width, width * vh / vw),
        (None, Some(height), Some((vw, vh))) => (height * vw / vh, height),
        (None, None, Some(view_box)) => view_box,
        (width, height, None) => (width.unwrap_or(300.0), height.unwrap_or(150.0)),
    };
    if [width, height]
        .into_iter()
        .any(|value| !value.is_finite() || value <= 0.0 || value > f64::from(u32::MAX))
    {
        return None;
    }
    Some((width.ceil() as u32, height.ceil() as u32))
}

// src/wmf/converter/svg/util.rs와 Studio svg-image-header.ts가 공유하는 형식.
// 허용된 단일 IDAT 이외의 청크(APNG, 별도 메타데이터 포함)는 받지 않는다.
fn is_brush_tile(tag: &str) -> bool {
    let Some(data) = tag
        .strip_prefix(r#"image height="8" href="data:image/png;base64,"#)
        .and_then(|s| s.strip_suffix(r#"" width="8" x="0" y="0""#))
    else {
        return false;
    };
    data.len() <= 512 && single_png(data, 8, 8, 2)
}

// WMF 변환기가 출력한 정수 좌표·내부 clip·일치하는 원본 크기만 허용한다.
// SVG 한 장당 최대 8 × 512 × 512 RGBA 픽셀로 디코딩 비용을 제한한다.
fn is_chart_bitmap(tag: &str) -> bool {
    fn digits(s: &str) -> bool {
        (1..=6).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_digit())
    }
    fn parse(tag: &str) -> Option<bool> {
        let (clip, rest) = tag
            .strip_prefix("image clip-path=\"url(#clip")?
            .split_once(")\" height=\"")?;
        let (height, rest) = rest.split_once("\" href=\"data:image/png;base64,")?;
        let (data, rest) = rest.split_once("\" id=\"elem")?;
        let (id, rest) = rest.split_once("\" preserveAspectRatio=\"none\" width=\"")?;
        let (width, rest) = rest.split_once("\" x=\"")?;
        let (x, y) = rest.strip_suffix('"')?.split_once("\" y=\"")?;
        if ![clip, id, width, height, x, y].into_iter().all(digits) || data.len() > 524_288 {
            return None;
        }
        let w = width.parse::<u32>().ok()?;
        let h = height.parse::<u32>().ok()?;
        Some((1..=512).contains(&w) && (1..=512).contains(&h) && single_png(data, w, h, 6))
    }
    parse(tag).unwrap_or(false)
}

fn single_png(data: &str, width: u32, height: u32, color_type: u8) -> bool {
    use base64::Engine;
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data) else {
        return false;
    };
    bytes.len() > 57
        && super::parse_png_header(&bytes).is_some_and(|p| p.width == width && p.height == height)
        && bytes[24..29] == [8, color_type, 0, 0, 0]
        && bytes[37..41] == *b"IDAT"
        && super::read_be_u32(&bytes, 33) == Some((bytes.len() - 57) as u32)
        && bytes.ends_with(b"\0\0\0\0IEND\xaeB\x60\x82")
}
