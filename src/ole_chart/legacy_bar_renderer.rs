//! 수동 값 축을 저장한 계열 하나의 가로 막대 차트를 원본 Section 여백으로 배치한다.
use std::fmt::Write;

use super::legacy_auto_combo_renderer::text_width_twip;
use super::legacy_column_layout::{inset, tick_sides, SECTION_EXTERNAL_TWIP};
use super::legacy_presentation::{Pen, Presentation, Text};
use super::svg_renderer::{
    chart_frame_device_stroke_width, escape_xml_text, font_attributes, format_axis_value,
    series_fill, stored_chart_backdrop,
};
use super::OleChart;

/// 차트 글자의 물리 칸(twip). 칸 높이는 저장 캐시의 폭·높이 비를 따른다.
fn text_cell(text: &Text) -> Option<[f64; 2]> {
    let metrics = &text.metrics;
    if !metrics.cache_valid || metrics.orientation != 0 || metrics.extent.iter().any(|v| *v <= 0) {
        return None;
    }
    let width = text_width_twip(&text.value, &text.font);
    let height = f64::from(metrics.extent[1]) * width / f64::from(metrics.extent[0]);
    (width > 0.0 && height.is_finite()).then_some([width, height])
}

/// 값 축과 범주 축은 서로 다른 글꼴을 저장할 수 있다. 세로 메트릭을 모르면
/// 캐시의 글자 칸 가운데를 SVG 글꼴의 central 기준선에 맞춘다.
fn label_frame(text: &Text, cached_height: f64, dpi: f64) -> (f64, f64, &'static str) {
    use crate::renderer::font_metrics_data::{find_metric, font_line_box_em};

    let family = &text.font.family;
    let size = text.font.size * dpi / 72.0;
    // 굴림의 글꼴 상자 위에는 바깥 줄 간격 0.148em이 붙고 올림은 0.859em이다.
    if find_metric(family, false, false).is_some_and(|m| m.metric.name == "Gulim") {
        return (size * 1.148, size * 1.007, "");
    }
    if let Some((above, below)) = font_line_box_em(family, false, false) {
        return (size * (above + below), size * above, "");
    }
    (
        cached_height,
        cached_height / 2.0,
        " dominant-baseline=\"central\"",
    )
}

fn axis_line(svg: &mut String, pen: Pen, [x1, y1, x2, y2]: [f64; 4], dpi: f64) -> Option<()> {
    if pen.enabled {
        let color = pen.color;
        let width = pen.width * dpi / 1440.0;
        write!(
            svg,
            "<path d=\"M{x1:.4} {y1:.4}L{x2:.4} {y2:.4}\" stroke=\"#{:02x}{:02x}{:02x}\" stroke-width=\"{width:.4}\"/>",
            color & 255,
            (color >> 8) & 255,
            (color >> 16) & 255
        )
        .ok()?;
    }
    Some(())
}

pub(super) fn render(
    chart: &OleChart,
    p: &Presentation,
    width: f64,
    height: f64,
    dpi: f64,
) -> Option<String> {
    let [series] = chart.series.as_slice() else {
        return None;
    };
    let [stored] = p.series.as_slice() else {
        return None;
    };
    let count = chart.categories.len();
    if p.chart_type != 11
        || p.axis_styles[1].percent_basis != 0
        || p.automatic_axes
        || stored.secondary
        || count == 0
        || series.values.len() != count
        || series.values.iter().any(|value| !value.is_finite())
        || ![width, height, dpi]
            .iter()
            .all(|v| v.is_finite() && *v > 0.0)
        || p.legend_section.as_ref().is_some_and(|s| s.visible)
        || p.title.is_some()
        || p.footnote.is_some()
    {
        return None;
    }
    let category = p.labels[0].as_ref()?;
    let tick = p.labels[1].as_ref()?;
    let [category_width, category_height] = text_cell(category)?;
    let [tick_width, tick_height] = text_cell(tick)?;
    // 저장 상자의 축 쪽 변과 축 사이 간격. 레이블을 숨긴 축은 칸을 예약하지 않는다.
    let category_gap = -f64::from(category.metrics.paint_rect[2]);
    let tick_gap = -f64::from(tick.metrics.paint_rect[3]);
    if category_gap < 0.0 || tick_gap < 0.0 {
        return None;
    }
    let category_visible = p.axis_styles[0].labels_visible;
    let tick_visible = p.axis_styles[1].labels_visible;
    if !category_visible || !tick_visible {
        return None;
    }

    // 막대 차트와 같은 Section 여백을 쓴다. 독립 한/글 2020 Print(문서 #884 139쪽)의 축은
    // 틀에서 왼쪽 524·위 217·오른쪽 272·아래 555 twip 떨어져 있다.
    let unit = dpi / 1440.0;
    let frame = p
        .backdrop
        .as_ref()
        .filter(|b| b.frame_enabled)
        .map_or(0.0, |b| b.frame_width);
    let margin = frame + SECTION_EXTERNAL_TWIP + inset(&p.plot_section);
    let left = (margin + category_width + category_gap) * unit;
    let right = width - (margin + tick_width / 2.0) * unit;
    let top = margin * unit;
    let bottom = height - (margin + tick_height + tick_gap) * unit;
    if left >= right || top >= bottom {
        return None;
    }

    let axis = p.axes[0];
    let position = |value: f64| {
        left + (value.clamp(axis.min, axis.max) - axis.min) / (axis.max - axis.min) * (right - left)
    };
    let base = position(0.0);
    let slot = (bottom - top) / count as f64;
    let bar_height = slot / (1.0 + p.x_gap);
    let outline =
        chart_frame_device_stroke_width(stored.width, dpi).max(dpi / crate::renderer::DEFAULT_DPI);
    let color = stored.color;
    let fill = series_fill(Some(p), 0);
    let category_font = font_attributes(Some(&category.font), dpi, "");
    let tick_font = font_attributes(Some(&tick.font), dpi, "");
    let (category_box, category_ascent, category_anchor) =
        label_frame(category, category_height * unit, dpi);
    let (_, tick_ascent, tick_anchor) = label_frame(tick, tick_height * unit, dpi);

    let mut svg = String::from("<g data-ole-chart-presentation=\"legacy-bar\">");
    svg.push_str(&stored_chart_backdrop(p, width, height, dpi)?);
    let (outward, inward) = tick_sides(p.axis_styles[1].tick_style, p.axis_styles[1].tick_length)?;
    axis_line(
        &mut svg,
        p.axis_styles[1].pen,
        [left, bottom, right, bottom],
        dpi,
    )?;
    let tick_top = bottom + tick_gap * unit;
    for index in 0..=axis.divisions {
        let fraction = f64::from(index) / f64::from(axis.divisions);
        let x = left + fraction * (right - left);
        axis_line(
            &mut svg,
            p.axis_styles[1].pen,
            [x, bottom - inward * unit, x, bottom + outward * unit],
            dpi,
        )?;
        let value = format_axis_value(axis.min + fraction * (axis.max - axis.min));
        let baseline = tick_top + tick_ascent;
        write!(svg, "<text x=\"{x:.4}\" y=\"{baseline:.4}\" {tick_font}{tick_anchor} text-anchor=\"middle\">{value}</text>").ok()?;
    }
    axis_line(
        &mut svg,
        p.axis_styles[0].pen,
        [left, top, left, bottom],
        dpi,
    )?;
    let category_x = left - (category_gap + category_width / 2.0) * unit;
    for (index, (category, value)) in chart.categories.iter().zip(&series.values).enumerate() {
        let slot_top = top + index as f64 * slot;
        let end = position(*value);
        let (x, bar_width) = (base.min(end), (end - base).abs());
        if bar_width > 0.0 {
            let y = slot_top + (slot - bar_height) / 2.0;
            write!(
                svg,
                "<rect x=\"{x:.4}\" y=\"{y:.4}\" width=\"{bar_width:.4}\" height=\"{bar_height:.4}\" fill=\"{fill}\" stroke=\"#{:02x}{:02x}{:02x}\" stroke-width=\"{outline:.4}\"/>",
                color & 255,
                (color >> 8) & 255,
                (color >> 16) & 255
            )
            .ok()?;
        }
        // 저장 세로 정렬 0은 칸 위, 2는 칸 가운데다.
        let cell_top = match p.labels[0].as_ref()?.metrics.vertical {
            0 => slot_top,
            2 => slot_top + slot / 2.0 - category_box / 2.0,
            _ => return None,
        };
        let baseline = cell_top + category_ascent;
        write!(svg, "<text x=\"{category_x:.4}\" y=\"{baseline:.4}\" {category_font}{category_anchor} text-anchor=\"middle\">{}</text>", escape_xml_text(category)).ok()?;
    }
    svg.push_str("</g>");
    Some(svg)
}
