//! OLE 미리보기에서 문서 전용 OOXML 차트 색상표를 복원한다.
//!
//! `hncChartStyle colorIndex=-1`은 고정 Office 팔레트가 아니다. 미리보기의
//! 막대 면색을 읽되, 값과 라벨은 항상 편집 가능한 OOXML 차트에서 그린다.

use std::collections::HashMap;

use base64::Engine;
use image::{DynamicImage, GenericImageView};

use crate::ole_chart::OleChart;
use crate::ooxml_chart::{BarGrouping, OoxmlChart, OoxmlChartType};

/// 원본 OLE의 차트 자료와 현재 OOXML이 같은 제목·계열을 가리키는지 확인한다.
pub(crate) fn saved_presentation_matches_chart_data(contents: &[u8], chart: &OoxmlChart) -> bool {
    let Ok(saved) = super::parse_ole_chart_contents(contents) else {
        return false;
    };
    saved.title == chart.title
        && (chart.categories.is_empty() || saved.categories == chart.categories)
        && saved.series.len() == chart.series.len()
        && saved
            .series
            .iter()
            .zip(&chart.series)
            .all(|(saved, current)| {
                // The legacy Contents values alone do not prove missing-point
                // ownership. A zero-valued preview can paint a marker where
                // the current cache has no point at all.
                current.missing_values.is_empty()
                    && current.missing_x_values.is_empty()
                    && saved.name.as_deref().unwrap_or_default() == current.name
                    && saved.values == current.values
            })
}

/// 저장 발표본이 지금 인쇄되는 기본 차트 테마의 색으로 그려졌는지 확인한다.
///
/// 한컴은 인쇄할 때 차트를 현재 테마로 다시 그린다. 저장본을 만든 제품의 기본 테마가 인쇄 제품과
/// 같으면 저장 비트맵이 곧 인쇄 결과지만, 옛 제품이 그린 비트맵은 색이 다르다. 문서 #771 40쪽은
/// 파랑·빨강·노랑·초록 막대로 저장돼 있고 한컴 2020 Print는 기본 테마의 파랑·주황·회색·노랑으로 그린다.
/// 기본 테마에서 풀린 계열 색이 비트맵에 하나라도 없으면 저장본을 인쇄 자원으로 쓰지 않는다.
/// 기본 테마가 아닌 색은 rhwp가 확정하지 못하므로 비교하지 않는다.
pub(crate) fn saved_presentation_uses_default_theme(
    chart: &OoxmlChart,
    preview_emf: &[u8],
    width: f64,
    height: f64,
) -> bool {
    const CHANNEL_TOLERANCE: u8 = 16;
    let theme: Vec<u32> = (0..6)
        .map(|index| crate::ooxml_chart::renderer::palette(index) & 0x00FF_FFFF)
        .collect();
    let mut wanted: Vec<u32> = chart
        .series
        .iter()
        .filter(|series| series.values.iter().any(|value| *value != 0.0))
        .filter_map(|series| series.color)
        .filter(|color| theme.contains(color))
        .collect();
    if chart.color_index != Some(-1) || wanted.is_empty() {
        return true;
    }
    let Ok(svg) = crate::emf::convert_to_svg(preview_emf, (0.0, 0.0, width as f32, height as f32))
    else {
        return true;
    };
    let Some(image) = preview_image(&svg) else {
        return true;
    };
    for pixel in image.to_rgb8().pixels() {
        wanted.retain(|color| {
            let rgb = [(color >> 16) as u8, (color >> 8) as u8, *color as u8];
            pixel
                .0
                .iter()
                .zip(rgb)
                .any(|(a, b)| a.abs_diff(b) > CHANNEL_TOLERANCE)
        });
        if wanted.is_empty() {
            return true;
        }
    }
    false
}

/// 범례의 글자 모양을 편집해도 같은 차트가 사용하는 문서 팔레트는 유지한다.
/// 주 복사본과 OLE 복사본의 나머지 내용은 이름공간을 포함해서 일치해야 한다.
pub(crate) fn preview_palette_matches_chart(primary: &[u8], fallback: &[u8]) -> bool {
    if primary == fallback {
        return true;
    }
    let (Ok(primary), Ok(fallback)) = (std::str::from_utf8(primary), std::str::from_utf8(fallback))
    else {
        return false;
    };
    let (Ok(primary), Ok(fallback)) = (
        roxmltree::Document::parse(primary),
        roxmltree::Document::parse(fallback),
    ) else {
        return false;
    };

    let mut pending = vec![(primary.root_element(), fallback.root_element())];
    while let Some((current, saved)) = pending.pop() {
        if current.tag_name() != saved.tag_name()
            || (current.is_text() && current.text() != saved.text())
            || current.attributes().len() != saved.attributes().len()
            || current.attributes().any(|attribute| {
                let saved_value = match attribute.namespace() {
                    Some(namespace) => saved.attribute((namespace, attribute.name())),
                    None => saved.attribute(attribute.name()),
                };
                saved_value != Some(attribute.value())
            })
        {
            return false;
        }

        let mut current_children = palette_xml_children(current);
        let mut saved_children = palette_xml_children(saved);
        for current in current_children.by_ref() {
            let Some(saved) = saved_children.next() else {
                return false;
            };
            pending.push((current, saved));
        }
        if saved_children.next().is_some() {
            return false;
        }
    }
    true
}

fn palette_xml_children<'a, 'input>(
    node: roxmltree::Node<'a, 'input>,
) -> impl Iterator<Item = roxmltree::Node<'a, 'input>> {
    const CHART_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
    let legend = node.has_tag_name((CHART_NS, "legend"));
    node.children().filter(move |child| {
        if child.is_element() {
            !(legend && child.has_tag_name((CHART_NS, "txPr")))
        } else {
            child.text().is_some_and(|text| !text.trim().is_empty()) && child.is_text()
        }
    })
}

fn saturated([r, g, b]: [u8; 3]) -> bool {
    r.max(g).max(b) - r.min(g).min(b) >= 30 && r.min(g).min(b) < 245
}

fn preview_image(svg: &str) -> Option<DynamicImage> {
    let mut best = None;
    let mut best_score = 0usize;
    for encoded in svg.split("data:image/png;base64,").skip(1) {
        let Some(encoded) = encoded.split('"').next() else {
            continue;
        };
        let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(encoded) else {
            continue;
        };
        if bytes.len() > 16 * 1024 * 1024 {
            continue;
        }
        let Ok(image) = image::load_from_memory(&bytes) else {
            continue;
        };
        if image.width() > 4096 || image.height() > 4096 {
            continue;
        }
        let score = image.to_rgb8().pixels().filter(|p| saturated(p.0)).count();
        if score > best_score {
            best_score = score;
            best = Some(image);
        }
    }
    if best_score > 100 {
        best
    } else {
        None
    }
}

fn bar_centers(image: &DynamicImage, wanted: usize) -> Vec<u32> {
    let (w, h) = image.dimensions();
    let rgb = image.to_rgb8();
    let start_y = h / 6;
    let end_y = h * 4 / 5;
    let counts: Vec<usize> = (0..w)
        .map(|x| {
            (start_y..end_y)
                .filter(|&y| saturated(rgb.get_pixel(x, y).0))
                .count()
        })
        .collect();
    let peak = *counts.iter().max().unwrap_or(&0);
    if peak < 12 {
        return Vec::new();
    }
    let threshold = (peak * 2 / 5).max(5);
    let mut runs = Vec::new();
    let mut start = None;
    for x in 0..=w {
        let active = x < w && counts[x as usize] >= threshold;
        match (start, active) {
            (None, true) => start = Some(x),
            (Some(s), false) => {
                if x - s >= 3 {
                    runs.push((s + x - 1) / 2);
                }
                start = None;
            }
            _ => {}
        }
    }
    if runs.len() == wanted {
        runs
    } else {
        Vec::new()
    }
}

fn sample_color(image: &DynamicImage, x: u32, y: f64) -> Option<u32> {
    let rgb = image.to_rgb8();
    let cy = y.round() as i32;
    let mut counts = HashMap::<u32, usize>::new();
    for dy in -2..=2 {
        for dx in -4..=4 {
            let (xx, yy) = (x as i32 + dx, cy + dy);
            if xx < 0 || yy < 0 || xx >= rgb.width() as i32 || yy >= rgb.height() as i32 {
                continue;
            }
            let [r, g, b] = rgb.get_pixel(xx as u32, yy as u32).0;
            if [r, g, b] == [255, 255, 255] {
                continue;
            }
            let color = ((r as u32) << 16) | ((g as u32) << 8) | b as u32;
            *counts.entry(color).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .filter(|(_, count)| *count >= 6)
        .map(|(color, _)| color)
}

/// 미리보기의 원래 계열 색을 쓰되 편집된 OOXML 값·라벨은 그대로 유지한다.
/// 기존 `Contents`의 값 배열을 좌표 추정에 쓰므로 데이터 편집 후에도 낡은
/// 미리보기 값으로 막대 길이를 되돌리지 않는다. 지원하지 않는 구조는 무변경이다.
pub fn apply_preview_palette(
    chart: &mut OoxmlChart,
    legacy_contents: &[u8],
    preview_emf: &[u8],
    width: f64,
    height: f64,
) -> bool {
    if chart.color_index != Some(-1)
        || chart.chart_type != OoxmlChartType::Column
        || chart.grouping != BarGrouping::Stacked
        || chart.is_3d
        || chart.series.len() < 2
    {
        return false;
    }
    let Ok(legacy) = crate::ole_chart::parse_ole_chart_contents(legacy_contents) else {
        return false;
    };
    if legacy.series.len() != chart.series.len()
        || legacy.series.iter().zip(&chart.series).any(|(old, new)| {
            old.values.len() != new.values.len()
                || old.name.as_deref().is_some_and(|name| name != new.name)
        })
    {
        return false;
    }
    let Ok(svg) = crate::emf::convert_to_svg(preview_emf, (0.0, 0.0, width as f32, height as f32))
    else {
        return false;
    };
    let Some(image) = preview_image(&svg) else {
        return false;
    };
    let Some(category_count) = legacy.series.first().map(|s| s.values.len()) else {
        return false;
    };
    let centers = bar_centers(&image, category_count);
    if centers.is_empty() {
        return false;
    }
    let rgb = image.to_rgb8();
    let mut palette = Vec::with_capacity(legacy.series.len());
    for series_idx in 0..legacy.series.len() {
        let Some((category, value)) = legacy.series[series_idx]
            .values
            .iter()
            .copied()
            .enumerate()
            .filter(|(ci, v)| *ci < centers.len() && *v > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return false;
        };
        let x = centers[category];
        let colored_y: Vec<u32> = (rgb.height() / 6..rgb.height() * 4 / 5)
            .filter(|&y| saturated(rgb.get_pixel(x, y).0))
            .collect();
        let (Some(top), Some(bottom)) = (colored_y.first(), colored_y.last()) else {
            return false;
        };
        let total: f64 = legacy
            .series
            .iter()
            .map(|s| s.values[category].max(0.0))
            .sum();
        if total <= 0.0 || bottom - top < 20 {
            return false;
        }
        let scale = (bottom - top + 1) as f64 / total;
        let preceding: f64 = legacy.series[..series_idx]
            .iter()
            .map(|s| s.values[category].max(0.0))
            .sum();
        let y = *bottom as f64 - (preceding + value / 2.0) * scale;
        let Some(color) = sample_color(&image, x, y) else {
            return false;
        };
        palette.push(color);
    }
    for (series, color) in chart.series.iter_mut().zip(palette) {
        series.color = Some(color);
    }
    true
}
