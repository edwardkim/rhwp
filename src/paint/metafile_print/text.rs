//! 공급한 실제 SFNT의 윤곽과 GDI 전진을 source 좌표에 준비한다.

use resvg::usvg;

use super::{
    frame::Frame,
    metrics::{reference_advances, FontMetrics},
    xml,
};
use crate::paint::metafile_fonts::{family, requests, MetafileFonts};

pub(super) const ATTRIBUTE: &str = "data-rhwp-print-wmf-text";

/// 기울임 얼굴이 없는 글꼴에 한컴 인쇄가 주는 기울기(`Tm`의 0.333, 문서 이슈 #165 3쪽).
const SYNTHETIC_SLANT: f64 = 0.333;

pub(super) struct Marker {
    pub(super) pdf: [f64; 4],
    pub(super) window: [f64; 8],
    pub(super) em: f64,
    pub(super) synthetic_bold: bool,
}

impl Marker {
    fn encode(&self) -> String {
        std::iter::once(1.0)
            .chain(self.pdf)
            .chain(self.window)
            .chain([self.em, f64::from(u8::from(self.synthetic_bold))])
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[cfg(any(feature = "native-skia", target_arch = "wasm32"))]
    pub(super) fn read(value: &str) -> Option<Self> {
        let values = xml::numbers::<15>(value)?;
        if values[0] != 1.0 || values[13] <= 0.0 || ![0.0, 1.0].contains(&values[14]) {
            return None;
        }
        Some(Self {
            pdf: values[1..5].try_into().ok()?,
            window: values[5..13].try_into().ok()?,
            em: values[13],
            synthetic_bold: values[14] == 1.0,
        })
    }
}

fn contents(node: roxmltree::Node<'_, '_>) -> String {
    node.descendants()
        .filter(|node| node.is_text())
        .filter_map(|node| node.text())
        .collect()
}

pub(super) fn prepare(
    svg: &[u8],
    frame: Frame,
    preceding_polygon: bool,
    fonts: &MetafileFonts,
) -> Option<Vec<u8>> {
    let source = std::str::from_utf8(svg).ok()?;
    let xml = roxmltree::Document::parse(source).ok()?;
    let database = fonts.database();
    let mut edits = Vec::new();
    let mut markers = Vec::new();
    let mut half_width_ascii = std::collections::HashMap::new();
    let user_clips: std::collections::HashSet<_> = xml
        .descendants()
        .filter(|node| {
            node.has_tag_name("clipPath")
                && node.attribute("clipPathUnits").unwrap_or("userSpaceOnUse") == "userSpaceOnUse"
        })
        .filter_map(|node| node.attribute("id"))
        .collect();
    for node in xml.descendants().filter(|node| node.has_tag_name("text")) {
        // 장치 글자 원점과 기존 SVG의 좌표 변환을 중복 적용하지 않는다.
        if node.ancestors().any(|parent| {
            ["transform", "mask", "opacity"]
                .iter()
                .any(|name| parent.has_attribute(*name))
        }) || node
            .ancestors()
            .skip(1)
            .any(|parent| parent.has_attribute("clip-path"))
        {
            return None;
        }
        // WMF의 글자 clip은 GDI 논리 창에 고정되어 있다. 글자 윤곽을 얻을 때만
        // 분리하고, 아래에서 원래 clip을 장치 글자 변환의 바깥에 다시 씌운다.
        let clip = node.attribute("clip-path");
        if let Some(clip) = clip {
            let id = clip.strip_prefix("url(#")?.strip_suffix(')')?;
            if !user_clips.contains(id) {
                return None;
            }
            edits.extend(xml::attributes(
                source,
                node,
                &[("clip-path", "none".into())],
            )?);
        }
        let id = node.attribute("id")?.to_owned();
        let window = xml::numbers::<8>(node.attribute("data-rhwp-wmf-window")?)?;
        let source_font = xml::numbers::<6>(node.attribute("data-rhwp-wmf-font")?)?;
        let em = xml::number(node, "font-size")?;
        let compact =
            preceding_polygon || node.attribute("data-rhwp-wmf-polygon-seen") == Some("1");
        let pdf = frame.text_matrix(window, compact)?;
        let family_names = svgtypes::parse_font_families(node.attribute("font-family")?).ok()?;
        let names = family_names
            .into_iter()
            .map(|name| match name {
                svgtypes::FontFamily::Named(value) => value,
                other => other.to_string(),
            })
            .collect::<Vec<_>>();
        let families = names.iter().map(|name| family(name)).collect::<Vec<_>>();
        let requested_weight = if source_font[4] == 0.0 {
            400
        } else {
            source_font[4] as u16
        };
        let face_id = database.query(&usvg::fontdb::Query {
            families: &families,
            weight: usvg::fontdb::Weight(requested_weight),
            style: if source_font[5] == 0.0 {
                usvg::fontdb::Style::Normal
            } else {
                usvg::fontdb::Style::Italic
            },
            ..Default::default()
        })?;
        let spans = node
            .children()
            .filter(|child| child.has_tag_name("tspan"))
            .collect::<Vec<_>>();
        let positions = spans
            .iter()
            .map(|span| xml::number(*span, "x"))
            .collect::<Option<Vec<_>>>();
        let selected = database.with_face_data(face_id, |bytes, index| {
            let face = ttf_parser::Face::parse(bytes, index).ok()?;
            let text = contents(node);
            // writer가 별도 defs에 보관하는 색 글꼴·가변 윤곽은 아직 이
            // 부분 추출 계약이 아니다. 다른 face의 누락 glyph도 혼합하지 않는다.
            if face.is_variable()
                || face.tables().glyf.is_none()
                || [*b"COLR", *b"SVG ", *b"CBDT", *b"sbix"].iter().any(|tag| {
                    face.raw_face()
                        .table(ttf_parser::Tag::from_bytes(tag))
                        .is_some()
                })
                || text
                    .chars()
                    .filter(|ch| !ch.is_control() && !ch.is_whitespace())
                    .any(|ch| !face.glyph_index(ch).is_some_and(|glyph| glyph.0 != 0))
            {
                return None;
            }
            let synthetic_bold = requested_weight >= 600 && face.weight().to_number() < 600;
            let synthetic_italic = source_font[5] != 0.0 && !face.is_italic();
            let advances = (|| {
                if node.attribute("data-rhwp-wmf-text-align") != Some("start auto 0") {
                    return None;
                }
                let positions = positions.as_ref()?;
                // 일부 구형 한글 글꼴은 post.isFixedPitch가 0이다. 고정폭 요청과
                // 전각 한글 run, 반각 ASCII 전체가 함께 확인된 경우에만 인정한다.
                let fixed_hangul = !face.is_monospaced()
                    && node.attribute("data-rhwp-wmf-fixed-pitch") == Some("1")
                    && positions.len() >= 2
                    && !text.is_empty()
                    && text.chars().all(|ch| {
                        ('가'..='힣').contains(&ch)
                            && face.glyph_index(ch).and_then(|g| face.glyph_hor_advance(g))
                                == Some(face.units_per_em())
                    })
                    && *half_width_ascii.entry(face_id).or_insert_with(|| {
                        (' '..='~').all(|ch| {
                            face.glyph_index(ch)
                                .filter(|g| g.0 != 0)
                                .and_then(|g| face.glyph_hor_advance(g))
                                .and_then(|width| width.checked_mul(2))
                                == Some(face.units_per_em())
                        })
                    });
                let metrics = FontMetrics::new(
                    bytes,
                    index,
                    source_font,
                    frame.device_scale((window[2], window[3]))?,
                    fixed_hangul,
                )?;
                spans
                    .iter()
                    .zip(positions.windows(2))
                    .map(|(span, pair)| metrics.advance(&contents(*span), pair[1] - pair[0]))
                    .collect::<Option<Vec<_>>>()
            })();
            let baseline = (|| {
                let edge = node.attribute("data-rhwp-wmf-cell-edge")?;
                let reference = xml::number(node, "data-rhwp-wmf-reference-y")?;
                if source_font[0] >= 0.0 || source_font[2..4] != [0.0, 0.0] {
                    return None;
                }
                let (_, scale) = frame.device_scale((window[2], window[3]))?;
                let ppem = (-source_font[0] * scale).round();
                if !(1.0..=f64::from(u16::MAX)).contains(&ppem) {
                    return None;
                }
                let (top, bottom) =
                    crate::paint::gdi_font_metrics::cell_extents(&face, ppem as u16)?;
                let offset = match edge {
                    "top" => top,
                    "bottom" => bottom,
                    _ => return None,
                };
                Some(reference + (f64::from(offset) / scale).round())
            })();
            let placed = (|| {
                if node.attribute("data-rhwp-wmf-text-align") != Some("start auto 0")
                    || node.children().any(|child| child.is_element())
                    || text.chars().count() < 2
                    || text.chars().any(char::is_control)
                    || source_font[0] >= 0.0
                    || source_font[1..4] != [0.0; 3]
                    || window[2] <= 0.0
                    || window[3] <= 0.0
                    || window[4..] != [1.0, 1.0, 0.0, 0.0]
                {
                    return None;
                }
                let advances = reference_advances(
                    &face,
                    &text,
                    -source_font[0],
                    (window[2], window[3]),
                    frame.reference_extent(),
                )?;
                let mut x = xml::number(node, "x")?;
                let mut body = String::new();
                for (ch, advance) in text.chars().zip(advances) {
                    let ch = ch.to_string();
                    let ch = quick_xml::escape::escape(&ch);
                    body.push_str(&format!("<tspan x=\"{x}\">{ch}</tspan>"));
                    x += advance;
                }
                Some(body)
            })();
            Some((advances, synthetic_bold, baseline, synthetic_italic, placed))
        })??;
        if let Some(body) = &selected.4 {
            let (first, last) = (node.first_child()?, node.last_child()?);
            edits.push((first.range().start..last.range().end, body.clone()));
        }
        if let Some(baseline) = selected.2 {
            edits.extend(xml::attributes(
                source,
                node,
                &[
                    ("y", baseline.to_string()),
                    ("dominant-baseline", "alphabetic".into()),
                ],
            )?);
        }
        if let (Some(advances), Some(positions)) = (selected.0, positions) {
            if let Some(first) = positions.first() {
                let mut current = *first;
                for (index, span) in spans.iter().enumerate() {
                    edits.extend(xml::attributes(
                        source,
                        *span,
                        &[("x", current.to_string())],
                    )?);
                    current += advances.get(index).copied().unwrap_or(0.0);
                }
            }
        }
        if selected.1 {
            edits.extend(xml::attributes(
                source,
                node,
                &[
                    (
                        "stroke",
                        node.attribute("fill").unwrap_or("black").to_owned(),
                    ),
                    ("stroke-width", (em * 0.02).to_string()),
                    ("stroke-linejoin", "round".into()),
                ],
            )?);
        }
        let baseline = selected.2.or_else(|| xml::number(node, "y"));
        let pdf = match (compact && clip.is_some(), xml::number(node, "x"), baseline) {
            (true, Some(x), Some(y)) => frame.clipped_text_matrix(pdf, window, [x, y])?,
            _ => pdf,
        };
        markers.push((
            id,
            node.range(),
            contents(node),
            clip,
            baseline.filter(|_| selected.3),
            Marker {
                pdf,
                window,
                em,
                synthetic_bold: selected.1,
            },
        ));
    }
    if markers.is_empty() {
        return Some(svg.to_vec());
    }
    let measured = xml::apply(source, edits)?;
    // 누락 glyph를 완료된 윤곽으로 캐시하지 않는다. Native의 시스템 font도
    // 실제 선택한 바이트로 coverage를 확인한 뒤 같은 database를 사용한다.
    fonts.coverage_fingerprint(&requests(measured.as_bytes())?)?;
    let options = usvg::Options {
        fontdb: database,
        resources_dir: None,
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: usvg::ImageHrefResolver::default_data_resolver(),
            resolve_string: Box::new(|_, _| None),
        },
        ..Default::default()
    };
    let tree = usvg::Tree::from_str(&measured, &options).ok()?;
    let written = tree.to_string(&usvg::WriteOptions {
        preserve_text: false,
        coordinates_precision: 12,
        transforms_precision: 12,
        ..Default::default()
    });
    if written.len() > xml::MAX_SVG_BYTES {
        return None;
    }
    let outlined = roxmltree::Document::parse(&written).ok()?;
    let groups = outlined
        .descendants()
        .filter_map(|node| Some((node.attribute("id")?, node)))
        .collect::<std::collections::HashMap<_, _>>();
    let mut replacements = Vec::new();
    for (id, range, text, clip, slant, marker) in markers {
        let body = if let Some(group) = groups.get(id.as_str()) {
            written.get(group.range())?
        } else if text.trim().is_empty() {
            "<g/>"
        } else {
            return None;
        };
        // 그림·mask defs는 원래 SVG를 보존한다. writer의 전체 문서를 다시
        // 사용하면 원본 pattern 격자와 공유 image/use의 프레임이 사라진다.
        let body = match slant {
            Some(baseline) => format!(
                "<g transform=\"matrix(1 0 {} 1 {} 0)\">{body}</g>",
                -SYNTHETIC_SLANT,
                baseline * SYNTHETIC_SLANT
            ),
            None => body.to_owned(),
        };
        let glyphs = format!("<g {ATTRIBUTE}=\"{}\">{body}</g>", marker.encode());
        let clipped = match clip {
            Some(clip) => format!(
                "<g clip-path=\"{}\">{glyphs}</g>",
                quick_xml::escape::escape(clip)
            ),
            None => glyphs,
        };
        replacements.push((range, clipped));
    }
    Some(xml::apply(source, replacements)?.into_bytes())
}
