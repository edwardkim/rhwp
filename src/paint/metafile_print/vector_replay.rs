//! 장치 재생 자료로 내리지 못한 WMF 벡터 그림의 글자 배율과 가는 펜을 인쇄본에 맞춘다.

use super::{xml, Catalogue};
use crate::model::{image::ImageEffect, style::ImageFillMode};
use crate::paint::{ResolvedImageKind, ResolvedImagePayload};
use crate::renderer::{
    image_resolver, metafile_geometry,
    render_tree::{BoundingBox, ImageNode},
};

/// 글자는 인쇄기가 적은 행렬로, 한 화소보다 가는 펜은 한 화소로 그린다.
///
/// 한/글 2020의 PDF 출력은 다각형을 한 번 그린 뒤부터 글자 행렬의 배율을 소수 셋째 자리까지만
/// 적는다. 좌표가 큰 도면은 글자만 선보다 큰 배율로 놓인다(문서 #641 Print: 115쪽 0.018653 → 0.019,
/// 118쪽 0.024733 → 0.025, 120쪽 가로 0.109175 → 0.109). 펜은 원래 배율로 적으므로 논리 폭 1은
/// 0.025px이고, PDF는 한 화소보다 가는 획을 표시할 수 있는 가장 가는 선으로 그린다.
pub(in crate::paint) fn place_vector_replay(
    image: &ImageNode,
    frame: BoundingBox,
    dpi: f64,
    catalogue: Option<&Catalogue>,
    payload: &mut ResolvedImagePayload,
) {
    if payload.mime != "image/svg+xml"
        || payload.kind != ResolvedImageKind::FormatConverted
        || payload.suppress_effects
        || image.effect != ImageEffect::RealPic
        || image.brightness != 0
        || image.contrast != 0
        || image.transform.has_transform()
        || !matches!(image.fill_mode, None | Some(ImageFillMode::FitToSize))
    {
        return;
    }
    let Some(source) = image.data.as_deref() else {
        return;
    };
    // WMFC 그림의 펜은 `device_stroke`가 인쇄 장치 좌표로 옮긴다.
    if image_resolver::detect_image_mime_type(source) != "image/x-wmf"
        || crate::parser::ole_container::emf_from_wmf_comment_chunks(source).is_some()
    {
        return;
    }
    if let Some(svg) = placed(image, frame, dpi, catalogue, &payload.data) {
        payload.data = svg.into_bytes();
    }
}

fn placed(
    image: &ImageNode,
    frame: BoundingBox,
    dpi: f64,
    catalogue: Option<&Catalogue>,
    data: &[u8],
) -> Option<String> {
    let svg = std::str::from_utf8(data).ok()?;
    let (width, height) = metafile_geometry::svg_viewport(data)?;
    let (_, _, crop_w, crop_h) = image.crop.map_or((0.0, 0.0, width, height), |crop| {
        crate::renderer::svg::compute_image_crop_src(
            crop,
            image_resolver::image_crop_reference(image),
            width,
            height,
        )
    });
    let scale = [frame.width / crop_w, frame.height / crop_h];
    if scale
        .iter()
        .any(|value| !value.is_finite() || *value <= 0.0)
    {
        return None;
    }
    let text = scale.map(|value| {
        let points = value * 72.0 / dpi;
        (points * 1000.0).round() / 1000.0 / points
    });
    let thinnest = 1.0 / scale[0].min(scale[1]);
    let compact = catalogue
        .and_then(|catalogue| catalogue.source(image.data.as_deref()?))
        .and_then(|source| source.preceding_polygon);
    let parsed = roxmltree::Document::parse(svg).ok()?;
    let mut polygon_seen = compact == Some(true);
    let mut edits = Vec::new();
    for node in parsed
        .root_element()
        .descendants()
        .filter(|node| node.is_element())
    {
        polygon_seen |= node.has_tag_name("polygon");
        if node.has_tag_name("text") {
            if polygon_seen && text.iter().all(|value| *value > 0.0) && !inside_transform(node) {
                let own = node.attribute("transform").unwrap_or_default();
                let transform = format!("scale({} {}) {own}", text[0], text[1]);
                edits.extend(xml::attributes(
                    svg,
                    node,
                    &[("transform", transform.trim_end().to_owned())],
                )?);
            }
        } else if node.attribute("stroke").is_some_and(|pen| pen != "none")
            && !node.has_attribute("transform")
            && !inside_transform(node)
            && xml::number(node, "stroke-width").is_some_and(|pen| pen < thinnest)
        {
            edits.extend(xml::attributes(
                svg,
                node,
                &[("stroke-width", thinnest.to_string())],
            )?);
        }
    }
    if edits.is_empty() {
        return None;
    }
    xml::apply(svg, edits)
}

/// 안쪽 svg나 변환 묶음은 자기 좌표계를 쓴다.
fn inside_transform(node: roxmltree::Node<'_, '_>) -> bool {
    node.ancestors().skip(1).any(|parent| {
        parent.has_attribute("transform")
            || parent.has_tag_name("defs")
            || (parent.has_tag_name("svg") && parent.parent_element().is_some())
    })
}
