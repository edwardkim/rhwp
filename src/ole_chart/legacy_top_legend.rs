//! 자동 축과 위쪽 범례를 가진 구형 2D 막대·꺾은선 차트(문서 #542).
//!
//! 저장 구역의 바깥여백·안쪽여백은 물리 twip 으로 쓰고, 범례 이름의 폭은 저장한 글 상자를 그대로
//! 쓴다. 한/글 Print 는 작은 배율로 저장된 이름 폭도 다시 재지 않아 긴 이름이 서로 겹친다.
use std::fmt::Write;

use super::legacy_auto_column_renderer::{line, rgb, text};
use super::legacy_auto_combo_renderer::text_width_twip;
use super::legacy_column_layout::{
    tick_sides, SECTION_EXTERNAL_TWIP, SECTION_INTERNAL_TWIP, SECTION_PADDING_TWIP,
};
use super::legacy_line_renderer::{attributes, draw_marker, LOCATION_CUSTOM};
use super::legacy_presentation::{Font, Presentation, Section, Text};
use super::svg_renderer::{chart_frame_device_stroke_width, format_axis_value, series_fill};
use super::OleChart;

/// 채움도 테두리도 없는 구역의 안쪽여백.
const SECTION_INSET_TWIP: f64 = 40.0;
/// 범례 표식과 이름 사이.
const LEGEND_TEXT_GAP_TWIP: f64 = 80.0;
/// 돋움 한 줄의 높이(em). 7·8·9pt 저장 글 상자 158.5·181.8·204.8 twip 에서 얻었다.
const DOTUM_LINE_EM: f64 = 1.1367;
/// 값 축 글자는 눈금보다 이만큼 아래에 놓인다.
const VALUE_TEXT_DROP_TWIP: f64 = 20.0;

fn line_height(font: &Font) -> Option<f64> {
    (font.family == "돋움").then_some(font.size * 20.0 * DOTUM_LINE_EM)
}

fn bare(section: &Section) -> bool {
    section.visible
        && section
            .backdrop
            .as_ref()
            .is_none_or(|b| !b.frame_enabled && b.fill_kind == 0 && !b.shadow_enabled)
}

/// 저장 최댓값을 열 칸 이하로 나누는 가장 작은 1·2·5 눈금의 칸 수.
fn divisions(max: f64) -> Option<usize> {
    let magnitude = 10f64.powf((max / 10.0).log10().floor());
    [1.0, 2.0, 5.0, 10.0].into_iter().find_map(|factor| {
        let count = max / (factor * magnitude);
        (count <= 10.0 + 1e-9 && (count - count.round()).abs() < 1e-6)
            .then_some(count.round() as usize)
    })
}

struct Legend {
    key: [f64; 2],
    /// 행마다 표식의 위끝과 이름의 가운데.
    rows: Vec<[f64; 2]>,
    columns: Vec<f64>,
    bottom: f64,
}

impl Legend {
    fn new(p: &Presentation, width: f64, frame: f64) -> Option<Self> {
        let font = p.legend_font.as_ref()?;
        let line = line_height(font)?;
        let mut stored = [0.0f64; 2];
        for series in &p.series {
            let label = series.legend.as_ref()?;
            let metrics = &label.metrics;
            if label.font != *font || !metrics.cache_valid || metrics.orientation != 0 {
                return None;
            }
            for (size, extent) in stored.iter_mut().zip(metrics.extent) {
                *size = size.max(f64::from(extent));
            }
        }
        // 꺾은선의 표식은 표식 크기 높이에 그 두 배 길이의 선을 함께 둔다.
        let marker = if p.chart_type == 3 {
            p.series.iter().map(|s| s.marker.size).fold(0.0, f64::max)
        } else {
            0.0
        };
        let height = stored[1].max(marker);
        let key = [height.max(2.0 * marker), height];
        if stored[0] <= 0.0 || height <= 0.0 {
            return None;
        }
        let step = key[0] + height / 2.0 + stored[0] + SECTION_INTERNAL_TWIP;
        let interior_top = frame + SECTION_EXTERNAL_TWIP + SECTION_INSET_TWIP;
        let available = width - 2.0 * interior_top - SECTION_PADDING_TWIP;
        let fit = ((available + SECTION_INTERNAL_TWIP) / step).floor() as usize;
        if fit == 0 {
            return None;
        }
        // 행 수를 먼저 정하고, 열 우선으로 채웠을 때 실제로 쓰는 열만 가운데에 놓는다.
        let rows = p.series.len().div_ceil(fit);
        let columns = p.series.len().div_ceil(rows);
        let minimum_step = height * 1.5;
        let grid = rows as f64 * minimum_step - height / 2.0;
        let interior = grid + SECTION_PADDING_TWIP;
        let cell = interior / rows as f64;
        let minimum = if rows == 1 { height } else { minimum_step };
        let first = interior_top
            + if cell >= minimum {
                (cell - height) / 2.0
            } else {
                0.0
            };
        let row_step = cell.max(minimum);
        let left =
            (width - (columns as f64 * step - SECTION_INTERNAL_TWIP) - SECTION_PADDING_TWIP) / 2.0;
        Some(Self {
            key,
            rows: (0..rows)
                .map(|row| {
                    let top = first + row as f64 * row_step;
                    let slot_end = if row == 0 { 0.75 } else { 1.0 };
                    // 이름은 저장 글 상자의 윗변에서 실제 글자 높이로 내려 그린다.
                    let slot_center = top + height * (slot_end - 0.25) / 2.0;
                    [top, slot_center - stored[1] / 2.0 + line / 2.0]
                })
                .collect(),
            columns: (0..columns)
                .map(|column| left + column as f64 * step)
                .collect(),
            bottom: interior_top + interior + SECTION_INSET_TWIP,
        })
    }
}

fn hidden_axis_titles(p: &Presentation) -> bool {
    p.axis_titles
        .iter()
        .take(2)
        .flatten()
        .all(|title| title.metrics.rect[..2] == [0, 0])
}

fn upright(label: &Text) -> bool {
    label.metrics.orientation == 0 && label.metrics.margin >= 0
}

pub(super) fn render(
    chart: &OleChart,
    p: &Presentation,
    width: f64,
    height: f64,
    dpi: f64,
) -> Option<String> {
    if !matches!(p.chart_type, 1 | 3)
        || !p.automatic_axes
        || ![width, height, dpi]
            .iter()
            .all(|value| value.is_finite() && *value > 0.0)
        || p.title.is_some()
        || p.footnote.is_some()
        || !hidden_axis_titles(p)
        || chart.categories.is_empty()
        || chart.series.is_empty()
        || chart.series.len() != p.series.len()
        || p.series
            .iter()
            .any(|s| s.secondary || s.point_labels.iter().any(Option::is_some))
        || chart.series.iter().any(|series| {
            series.values.len() != chart.categories.len()
                || series.values.iter().any(|v| !v.is_finite() || *v < 0.0)
        })
        || p.axis_styles[..2]
            .iter()
            .any(|axis| !axis.labels_visible || axis.minor_grid.enabled || axis.scale != 0)
        || p.axis_styles[0].category_steps.is_some()
        || !matches!(p.plot_section.location, 1 | LOCATION_CUSTOM)
        || !bare(&p.plot_section)
    {
        return None;
    }
    let legend_section = p.legend_section.as_ref()?;
    if legend_section.location != 1 || !bare(legend_section) {
        return None;
    }
    let backdrop = p.backdrop.as_ref()?;
    if backdrop.shadow_enabled || !matches!(backdrop.fill_kind, 0 | 1) {
        return None;
    }
    let category = p.labels[0].as_ref()?;
    let value = p.labels[1].as_ref()?;
    if !upright(category) || !upright(value) {
        return None;
    }
    // 저장 최댓값은 한/글이 마지막으로 그린 눈금이다. 지금 자료를 담지 못하거나 두 칸 넘게
    // 남으면 자료가 바뀐 것이다.
    let max = value.numeric_value.filter(|v| v.is_finite() && *v > 0.0)?;
    let count = divisions(max)?;
    let high = chart
        .series
        .iter()
        .flat_map(|series| series.values.iter().copied())
        .fold(0.0, f64::max);
    if high > max || high + 2.0 * max / count as f64 <= max {
        return None;
    }

    let unit = dpi / 1440.0;
    let [w, h] = [width / unit, height / unit];
    let frame = if backdrop.frame_enabled {
        backdrop.frame_width
    } else {
        0.0
    };
    let legend = Legend::new(p, w, frame)?;

    // 아래 좌표는 모두 twip 이다.
    let edge = frame + SECTION_EXTERNAL_TWIP;
    let section = if p.plot_section.location == LOCATION_CUSTOM {
        let [x0, y0, x1, y1] = p.plot_section.rect;
        let sx = w / (p.extent[2] - p.extent[0]);
        let sy = h / (p.extent[3] - p.extent[1]);
        [
            (x0 - p.extent[0]) * sx,
            (p.extent[3] - y1) * sy,
            (x1 - p.extent[0]) * sx,
            (p.extent[3] - y0) * sy,
        ]
    } else {
        [
            edge,
            legend.bottom + SECTION_EXTERNAL_TWIP,
            w - edge,
            h - edge,
        ]
    };
    let [category_style, value_style] = [p.axis_styles[0], p.axis_styles[1]];
    let category_ticks = tick_sides(category_style.tick_style, category_style.tick_length)?;
    let value_ticks = tick_sides(value_style.tick_style, value_style.tick_length)?;
    let category_gap = f64::from(category.metrics.margin) + category_ticks.1;
    let value_gap = f64::from(value.metrics.margin) + value_ticks.1;
    let value_width = text_width_twip(&format_axis_value(max), &value.font);
    let value_line = line_height(&value.font)?;
    let category_line = line_height(&category.font)?;
    let left = section[0] + SECTION_INSET_TWIP + value_width + value_gap;
    let right = section[2] - SECTION_INSET_TWIP;
    let slot = (right - left) / chart.categories.len() as f64;
    // 자리는 글 상자의 좌우 여백까지 담기는지로 잡고, 그릴 때는 글자만 담기면 한 줄로 둔다.
    let margins = 2.0 * f64::from(category.metrics.margin);
    let mut reserved = 1;
    let mut labels = Vec::new();
    for label in &chart.categories {
        let label = label.trim();
        let label_width = text_width_twip(label, &category.font);
        let words: Vec<&str> = label.split_whitespace().collect();
        if label_width + margins > slot {
            reserved = reserved.max(words.len());
        }
        labels.push(if label_width > slot {
            words
        } else {
            vec![label]
        });
    }
    let top = section[1] + SECTION_INSET_TWIP + value_line / 2.0;
    let bottom = section[3] - SECTION_INSET_TWIP - category_gap - category_line * reserved as f64;
    if slot <= 0.0 || (bottom - top) / (count as f64) < value_line / 2.0 {
        return None;
    }

    let px = |v: f64| v * unit;
    let y = |number: f64| bottom - (bottom - top) * number / max;
    let mut svg = String::new();
    if backdrop.fill_kind == 1 {
        let _ = write!(
            svg,
            "<rect width=\"{width:.4}\" height=\"{height:.4}\" fill=\"{}\"/>",
            rgb(backdrop.fill_color)
        );
    }
    if backdrop.frame_enabled {
        let stroke = chart_frame_device_stroke_width(backdrop.frame_width, dpi).max(dpi / 96.0);
        let _ = write!(
            svg,
            "<rect x=\"{:.4}\" y=\"{:.4}\" width=\"{:.4}\" height=\"{:.4}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{stroke:.4}\" shape-rendering=\"crispEdges\"/>",
            stroke / 2.0,
            stroke / 2.0,
            width - stroke,
            height - stroke,
            rgb(backdrop.frame_color)
        );
    }
    let mut draw = |bounds: [f64; 4], pen, axis| line(&mut svg, bounds.map(px), pen, dpi, axis);
    for index in 0..=count {
        let yy = y(max * index as f64 / count as f64);
        draw([left, yy, right, yy], value_style.major_grid, false);
        let tick = [left - value_ticks.1, yy, left + value_ticks.0, yy];
        draw(tick, value_style.pen, true);
    }
    draw([left, top, left, bottom], value_style.pen, true);
    draw([left, bottom, right, bottom], category_style.pen, true);
    if category_ticks != (0.0, 0.0) {
        // 범주 눈금은 축 선의 두께만큼 더 길다.
        let inside = category_ticks.0 + category_style.pen.width;
        for index in 0..=chart.categories.len() {
            let x = left + slot * index as f64;
            let tick = [x, bottom - inside, x, bottom + category_ticks.1];
            draw(tick, category_style.pen, true);
        }
    }

    let value_attrs = attributes(&value.font, dpi)?;
    let value_center = left - value_gap - value_width / 2.0;
    for index in 0..=count {
        let number = max * index as f64 / count as f64;
        let at = y(number) + VALUE_TEXT_DROP_TWIP;
        let label = format_axis_value(number);
        text(
            &mut svg,
            &label,
            px(value_center),
            px(at),
            &value_attrs,
            "middle",
        );
    }
    let category_attrs = attributes(&category.font, dpi)?;
    for (index, words) in labels.iter().enumerate() {
        let x = left + slot * (index as f64 + 0.5);
        for (row, word) in words.iter().enumerate() {
            let at = bottom + category_gap + category_line * (row as f64 + 0.5);
            text(&mut svg, word, px(x), px(at), &category_attrs, "middle");
        }
    }

    let series_count = chart.series.len();
    if p.chart_type == 1 {
        let bar = slot / (series_count as f64 + (series_count - 1) as f64 * p.bar_gap + p.x_gap);
        for (index, series) in chart.series.iter().enumerate() {
            let fill = series_fill(Some(p), index);
            for (position, number) in series.values.iter().enumerate() {
                let x = left
                    + position as f64 * slot
                    + bar * p.x_gap / 2.0
                    + index as f64 * bar * (1.0 + p.bar_gap);
                let yy = y(*number);
                let _ = write!(
                    svg,
                    "<rect x=\"{:.4}\" y=\"{:.4}\" width=\"{:.4}\" height=\"{:.4}\" fill=\"{fill}\"/>",
                    px(x),
                    px(yy),
                    px(bar),
                    px(bottom - yy)
                );
            }
        }
    } else {
        // 뒤 계열부터 그려 첫 계열이 맨 위에 온다.
        for (series, style) in chart.series.iter().zip(&p.series).rev() {
            let points: Vec<[f64; 2]> = series
                .values
                .iter()
                .enumerate()
                .map(|(index, number)| [px(left + slot * (index as f64 + 0.5)), px(y(*number))])
                .collect();
            let mut path = String::new();
            for (index, [x, y]) in points.iter().enumerate() {
                let command = if index == 0 { 'M' } else { 'L' };
                let _ = write!(path, "{command}{x:.4} {y:.4}");
            }
            let _ = write!(
                svg,
                "<path d=\"{path}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.4}\"/>",
                rgb(style.color),
                px(style.width)
            );
            if style.marker.visible {
                for [x, y] in points {
                    draw_marker(&mut svg, style.marker, x, y, unit)?;
                }
            }
        }
    }

    let legend_attrs = attributes(p.legend_font.as_ref()?, dpi)?;
    for (index, style) in p.series.iter().enumerate() {
        let rows = legend.rows.len();
        let x = legend.columns[index / rows];
        let [key_top, text_center] = legend.rows[index % rows];
        let [key_width, key_height] = legend.key;
        if p.chart_type == 1 {
            let _ = write!(
                svg,
                "<rect x=\"{:.4}\" y=\"{:.4}\" width=\"{:.4}\" height=\"{:.4}\" fill=\"{}\"/>",
                px(x),
                px(key_top),
                px(key_width),
                px(key_height),
                series_fill(Some(p), index)
            );
        } else {
            let center = key_top + key_height / 2.0;
            let _ = write!(
                svg,
                "<path d=\"M{:.4} {:.4}H{:.4}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.4}\"/>",
                px(x),
                px(center),
                px(x + key_width),
                rgb(style.color),
                px(style.width)
            );
            if style.marker.visible {
                let middle = px(x + key_width / 2.0);
                draw_marker(&mut svg, style.marker, middle, px(center), unit)?;
            }
        }
        text(
            &mut svg,
            &style.legend.as_ref()?.value,
            px(x + key_width + LEGEND_TEXT_GAP_TWIP),
            px(text_center),
            &legend_attrs,
            "start",
        );
    }
    Some(format!(
        "<g data-ole-chart-presentation=\"legacy-top-legend\">{svg}</g>"
    ))
}
