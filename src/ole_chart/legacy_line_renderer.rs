//! 구형 2D 꺾은선 차트를 저장 Section·글 상자 캐시·표식 정보로 그린다.
//!
//! 저장 캐시와 인쇄 장치는 글자 상자의 배율이 다르다. 저장 상자 크기는 축 레이블에서 잰 배율로
//! 옮기고, 여백과 눈금 길이는 twip 그대로 쓴다.
use std::fmt::Write;

use super::legacy_auto_column_renderer::{line, rgb, text};
use super::legacy_auto_combo_renderer::automatic_axis;
use super::legacy_column_layout::{
    inset, tick_sides, SECTION_EXTERNAL_TWIP, SECTION_INTERNAL_TWIP, SECTION_PADDING_TWIP,
};
use super::legacy_custom_line_layout::CustomLineLayout;
use super::legacy_presentation::{Axis, Font, Marker, Presentation, Series};
use super::legacy_text_metrics::measure;
use super::svg_renderer::{chart_frame_device_stroke_width, font_attributes, format_axis_value};
use super::OleChart;

/// 값 레이블 상자의 아래끝과 점 사이의 저장 거리(저장 상자 배율).
const POINT_LABEL_GAP_TWIP: f64 = 220.0;
/// 저장 좌표가 정수 twip 으로 반올림되며 생기는 오차.
const CACHE_ROUNDING_TWIP: f64 = 3.0;
/// 사용자가 끌어 놓은 구역. 저장 사각형이 곧 위치다.
pub(super) const LOCATION_CUSTOM: u16 = 8;
/// 로그 눈금의 저장 종류.
const SCALE_LOG: u16 = 1;
const WHITE: u32 = 0x00ff_ffff;

/// 굵은꼴(1)만 있는 글꼴까지 옮긴다. 다른 꾸밈은 지원하지 않는다.
pub(super) fn attributes(font: &Font, dpi: f64) -> Option<String> {
    if font.style > 1 || font.effects != 0 {
        return None;
    }
    let plain = Font {
        style: 0,
        ..font.clone()
    };
    let attrs = font_attributes(Some(&plain), dpi, "");
    Some(if font.style == 1 {
        attrs.replace("font-weight=\"normal\"", "font-weight=\"bold\"")
    } else {
        attrs
    })
}

/// 사각형 표식의 변. 저장 크기 100·60 을 한/글은 80·50 twip 으로 테두리 없이 찍는다.
const SQUARE_MARKER_SIDE: f64 = 0.8;

/// 표식의 윤곽. 채운 사각형(10)·마름모(11)·삼각형(12)만 알려져 있다.
fn marker_path(marker: Marker, x: f64, y: f64, unit: f64) -> Option<String> {
    let half = marker.size / 2.0 * unit;
    match marker.style {
        10 => {
            let half = half * SQUARE_MARKER_SIDE;
            Some(format!(
                "M{:.4} {:.4}H{:.4}V{:.4}H{:.4}Z",
                x - half,
                y - half,
                x + half,
                y + half,
                x - half
            ))
        }
        11 => Some(format!(
            "M{:.4} {y:.4}L{x:.4} {:.4}L{:.4} {y:.4}L{x:.4} {:.4}Z",
            x - half,
            y - half,
            x + half,
            y + half
        )),
        // 반지름이 크기의 절반인 원에 내접하는 정삼각형이다.
        12 => {
            let side = half * 3f64.sqrt() / 2.0;
            Some(format!(
                "M{x:.4} {:.4}L{:.4} {:.4}H{:.4}Z",
                y - half,
                x + side,
                y + half / 2.0,
                x - side
            ))
        }
        _ => None,
    }
}

/// 선으로만 그리는 표식의 윤곽. 가로줄(0)·더하기(1)·곱하기(2)·별표(3)다.
/// 빗금은 반지름이 크기의 절반인 원 안에 든다.
fn stroked_marker_path(marker: Marker, x: f64, y: f64, unit: f64) -> Option<String> {
    let half = marker.size / 2.0 * unit;
    let bar =
        |dx: f64, dy: f64| format!("M{:.4} {:.4}L{:.4} {:.4}", x - dx, y - dy, x + dx, y + dy);
    let slant = half * std::f64::consts::FRAC_1_SQRT_2;
    let cross = || bar(slant, slant) + &bar(slant, -slant);
    let plus = || bar(half, 0.0) + &bar(0.0, half);
    match marker.style {
        0 => Some(bar(half, 0.0)),
        1 => Some(plus()),
        2 => Some(cross()),
        3 => Some(cross() + &plus()),
        _ => None,
    }
}

/// 축 범위에서 값이 놓이는 비율. 로그 축에는 양수만 놓인다.
pub(super) fn fraction(axis: Axis, scale: u16, value: f64) -> Option<f64> {
    match scale {
        0 => Some((value - axis.min) / (axis.max - axis.min)),
        SCALE_LOG if axis.min > 0.0 && value > 0.0 => {
            Some((value / axis.min).ln() / (axis.max / axis.min).ln())
        }
        _ => None,
    }
}

/// 눈금 값. 로그 축은 양 끝과 그 사이 10의 거듭제곱만 확인했다.
fn tick_values(axis: Axis, scale: u16) -> Vec<f64> {
    if scale != SCALE_LOG {
        return (0..=axis.divisions)
            .map(|index| {
                axis.min + (axis.max - axis.min) * f64::from(index) / f64::from(axis.divisions)
            })
            .collect();
    }
    let mut values = vec![axis.min];
    let mut decade = 10f64.powf(axis.min.log10().floor() + 1.0);
    while decade < axis.max {
        values.push(decade);
        decade *= 10.0;
    }
    values.push(axis.max);
    values
}

/// 저장한 값 레이블이 모두 점 바로 위에 놓였는가. 축 원점은 그림 영역의 가운데다.
fn labels_above_points(style: &Series, values: &[f64], axis: Axis, plot_height: f64) -> bool {
    style
        .point_labels
        .iter()
        .zip(values)
        .filter_map(|(label, value)| label.as_ref().map(|label| (label, *value)))
        .all(|(label, value)| {
            let point = plot_height * ((value - axis.min) / (axis.max - axis.min) - 0.5);
            label.position.is_none()
                && (f64::from(label.text.metrics.rect[1]) - point - POINT_LABEL_GAP_TWIP).abs()
                    <= CACHE_ROUNDING_TWIP
        })
}

pub(super) fn draw_marker(
    svg: &mut String,
    marker: Marker,
    x: f64,
    y: f64,
    unit: f64,
) -> Option<()> {
    if let Some(path) = stroked_marker_path(marker, x, y, unit) {
        let _ = write!(
            svg,
            "<path d=\"{path}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.4}\"/>",
            rgb(marker.pen.color),
            marker.pen.width * unit
        );
        return Some(());
    }
    if marker.style == 9 {
        // 동그라미는 테두리 없이 크기만큼 채운다.
        let _ = write!(
            svg,
            "<circle cx=\"{x:.4}\" cy=\"{y:.4}\" r=\"{:.4}\" fill=\"{}\"/>",
            marker.size / 2.0 * unit,
            rgb(marker.fill)
        );
        return Some(());
    }
    let path = marker_path(marker, x, y, unit)?;
    let fill = rgb(marker.fill);
    let _ = write!(svg, "<path d=\"{path}\" fill=\"{fill}\"");
    if marker.style != 10 {
        let _ = write!(
            svg,
            " stroke=\"{}\" stroke-width=\"{:.4}\"",
            rgb(marker.pen.color),
            marker.pen.width * unit
        );
    }
    svg.push_str("/>");
    Some(())
}

pub(super) fn render(
    chart: &OleChart,
    p: &Presentation,
    width: f64,
    height: f64,
    dpi: f64,
) -> Option<String> {
    if p.chart_type != 3
        || ![width, height, dpi]
            .iter()
            .all(|value| value.is_finite() && *value > 0.0)
        || chart.categories.is_empty()
        || chart.series.len() != p.series.len()
        || chart.series.iter().any(|series| {
            series.values.len() != chart.categories.len()
                || series.values.iter().any(|value| !value.is_finite())
        })
        || p.footnote.is_some()
        || !p.plot_section.visible
        || !p.axis_styles[0].labels_visible
        || !p.axis_styles[1].labels_visible
    {
        return None;
    }
    let custom = p.plot_section.location == LOCATION_CUSTOM;
    let secondary = p.series.iter().any(|series| series.secondary);
    // 자동 배치에 범례·보조축·로그 축이 함께 있는 꺾은선 차트는 확인한 출력이 없다.
    if !custom
        && (p.plot_section.location != 1
            || p.legend_font.is_some()
            || secondary
            || p.axis_styles[1].scale != 0)
    {
        return None;
    }
    let backdrop = p.backdrop.as_ref()?;
    // 로그 축의 중간 눈금 규칙은 확인하지 못했다. 축이 흰색이라 보이지 않을 때만 그린다.
    for (index, used) in [(1, true), (2, secondary)] {
        let style = p.axis_styles[index];
        if used
            && style.scale != 0
            && (style.pen.color != WHITE
                || style.major_grid.enabled
                || p.labels[index].as_ref()?.font.color != WHITE
                || (backdrop.fill_kind == 1 && backdrop.fill_color != WHITE))
        {
            return None;
        }
    }
    if backdrop.shadow_enabled || !matches!(backdrop.fill_kind, 0 | 1) {
        return None;
    }
    let category = p.labels[0].as_ref()?;
    let value = p.labels[1].as_ref()?;
    let axis = if p.automatic_axes {
        let axis = automatic_axis(
            chart
                .series
                .iter()
                .flat_map(|series| series.values.iter().copied()),
            false,
        )?;
        // 저장 눈금 캐시는 마지막으로 그린 최댓값이다. 다시 센 눈금과 다르면 그리지 않는다.
        if value.numeric_value != Some(axis.max) {
            return None;
        }
        axis
    } else {
        p.axes[0]
    };

    let unit = dpi / 1440.0;
    let value_size = measure(value, &value.font, dpi)?;
    let category_size = measure(category, &category.font, dpi)?;
    let cache = value_size.cache_unit;
    let value_gap = -f64::from(value.metrics.paint_rect[2]) * unit;
    let category_gap = -f64::from(category.metrics.paint_rect[3]) * unit;
    if value_gap < 0.0 || category_gap < 0.0 {
        return None;
    }
    let sx = width / (p.extent[2] - p.extent[0]);
    let sy = height / (p.extent[3] - p.extent[1]);
    let frame = if backdrop.frame_enabled {
        backdrop.frame_width
    } else {
        0.0
    };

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

    // 제목. 끌어 놓은 제목은 저장 사각형을 표시 크기에 비례해 옮기고, 그 아래에서 그림 영역이
    // 시작한다.
    let mut reserved_top = frame * unit;
    if let (Some(title), Some(section)) = (p.title.as_ref(), p.title_section.as_ref()) {
        let attrs = attributes(&title.font, dpi)?;
        let title_height = f64::from(title.metrics.extent[1]) * cache;
        let (x, y, anchor) = if section.location == LOCATION_CUSTOM {
            reserved_top = (p.extent[3] - section.rect[1]) * sy;
            let rect = title.metrics.paint_rect.map(f64::from);
            let (x, anchor) = match title.metrics.horizontal {
                0 => (rect[0], "start"),
                1 => (rect[2], "end"),
                _ => ((rect[0] + rect[2]) / 2.0, "middle"),
            };
            let y = match title.metrics.vertical {
                0 => (p.extent[3] - rect[3]) * sy + title_height / 2.0,
                1 => (p.extent[3] - rect[1]) * sy - title_height / 2.0,
                _ => (p.extent[3] - (rect[1] + rect[3]) / 2.0) * sy,
            };
            ((x - p.extent[0]) * sx, y, anchor)
        } else {
            let block = title_height + SECTION_PADDING_TWIP * unit;
            let start = reserved_top + (SECTION_EXTERNAL_TWIP + SECTION_INTERNAL_TWIP) * unit;
            reserved_top = start + block + SECTION_INTERNAL_TWIP * unit;
            (width / 2.0, start + block / 2.0, "middle")
        };
        text(&mut svg, &title.value, x, y, &attrs, anchor);
    }

    let margin = (SECTION_EXTERNAL_TWIP + inset(&p.plot_section)) * unit;
    let layout = if custom {
        Some(CustomLineLayout::new(
            p,
            chart.categories.len(),
            [width, height],
            dpi,
        )?)
    } else {
        None
    };
    let [left, top, right, bottom] = match &layout {
        Some(layout) => layout.plot,
        None => [
            frame * unit + margin + value_size.width + value_gap,
            reserved_top + margin + value_size.height / 2.0,
            width - frame * unit - margin,
            height - frame * unit - margin - category_size.height - category_gap,
        ],
    };
    if ![left, right, top, bottom].iter().all(|v| v.is_finite()) || right <= left || bottom <= top {
        return None;
    }
    let scale = p.axis_styles[1].scale;
    let y = |number: f64, axis: Axis, scale: u16| {
        fraction(axis, scale, number).map(|at| bottom - (bottom - top) * at)
    };

    // 축·눈금·레이블.
    let value_style = p.axis_styles[1];
    let category_style = p.axis_styles[0];
    let (inside, outside) = tick_sides(value_style.tick_style, value_style.tick_length * unit)?;
    let value_attrs = attributes(&value.font, dpi)?;
    let value_center = left - value_gap - value_size.width / 2.0;
    for number in tick_values(axis, scale) {
        let yy = y(number, axis, scale)?;
        line(
            &mut svg,
            [left, yy, right, yy],
            value_style.major_grid,
            dpi,
            false,
        );
        line(
            &mut svg,
            [left - outside, yy, left + inside, yy],
            value_style.pen,
            dpi,
            true,
        );
        text(
            &mut svg,
            &format_axis_value(number),
            value_center,
            yy,
            &value_attrs,
            "middle",
        );
    }
    line(
        &mut svg,
        [left, top, left, bottom],
        value_style.pen,
        dpi,
        true,
    );
    line(
        &mut svg,
        [left, bottom, right, bottom],
        category_style.pen,
        dpi,
        true,
    );
    if let (true, Some(label)) = (secondary, p.labels[2].as_ref()) {
        let style = p.axis_styles[2];
        let (inside, outside) = tick_sides(style.tick_style, style.tick_length * unit)?;
        let size = measure(label, &label.font, dpi)?;
        let gap = f64::from(label.metrics.paint_rect[0]) * unit;
        let attrs = attributes(&label.font, dpi)?;
        for number in tick_values(p.axes[1], style.scale) {
            let yy = y(number, p.axes[1], style.scale)?;
            let tick = [right - inside, yy, right + outside, yy];
            line(&mut svg, tick, style.pen, dpi, true);
            let center = right + gap + size.width / 2.0;
            let value = format_axis_value(number);
            text(&mut svg, &value, center, yy, &attrs, "middle");
        }
        line(&mut svg, [right, top, right, bottom], style.pen, dpi, true);
    }
    let slot = (right - left) / chart.categories.len() as f64;
    let x = |index: usize| left + (index as f64 + 0.5) * slot;
    let category_attrs = attributes(&category.font, dpi)?;
    for (index, label) in chart.categories.iter().enumerate() {
        text(
            &mut svg,
            label.trim(),
            x(index),
            bottom + category_gap + category_size.height / 2.0,
            &category_attrs,
            "middle",
        );
    }

    // 뒤 계열부터 그려 첫 계열이 맨 위에 온다. 빈 자료 칸은 0 으로 그린다.
    let cached_plot = f64::from(value.metrics.rect[1] + value.metrics.rect[3]) / 2.0;
    for (series, style) in chart.series.iter().zip(&p.series).rev() {
        if !custom && !labels_above_points(style, &series.values, axis, cached_plot) {
            return None;
        }
        let (series_axis, series_scale) = if style.secondary {
            (p.axes[1], p.axis_styles[2].scale)
        } else {
            (axis, scale)
        };
        let points: Vec<[f64; 2]> = series
            .values
            .iter()
            .enumerate()
            .map(|(index, number)| Some([x(index), y(*number, series_axis, series_scale)?]))
            .collect::<Option<_>>()?;
        let mut path = String::new();
        for (index, [px, py]) in points.iter().enumerate() {
            let _ = write!(
                path,
                "{}{px:.4} {py:.4}",
                if index == 0 { 'M' } else { 'L' }
            );
        }
        let _ = write!(
            svg,
            "<path d=\"{path}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.4}\"/>",
            rgb(style.color),
            style.width * unit
        );
        if style.marker.visible {
            for [px, py] in &points {
                draw_marker(&mut svg, style.marker, *px, *py, unit)?;
            }
        }
        for (index, ([px, py], label)) in points.iter().zip(&style.point_labels).enumerate() {
            let Some(label) = label else { continue };
            let height = f64::from(label.text.metrics.extent[1]);
            let [px, py] = match &layout {
                Some(layout) => {
                    let at = fraction(series_axis, series_scale, series.values[index])?;
                    layout.label_center([*px, *py], [index as f64, at], label, cache)
                }
                None => [*px, py - (POINT_LABEL_GAP_TWIP + height / 2.0) * cache],
            };
            text(
                &mut svg,
                &label.text.value,
                px,
                py,
                &attributes(&label.text.font, dpi)?,
                "middle",
            );
        }
    }
    if let Some(legend) = layout.as_ref().and_then(|layout| layout.legend.as_ref()) {
        for (index, style) in p.series.iter().enumerate() {
            let label = style.legend.as_ref()?;
            let yy = legend.first_row + legend.row_step * index as f64;
            let _ = write!(
                svg,
                "<path d=\"M{:.4} {yy:.4}H{:.4}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.4}\"/>",
                legend.key[0],
                legend.key[1],
                rgb(style.color),
                style.width * unit
            );
            if style.marker.visible {
                let center = (legend.key[0] + legend.key[1]) / 2.0;
                draw_marker(&mut svg, style.marker, center, yy, unit)?;
            }
            let attrs = attributes(p.legend_font.as_ref()?, dpi)?;
            let center = yy - legend.text_lift[index.min(1)];
            text(&mut svg, &label.value, legend.text, center, &attrs, "start");
        }
    }
    Some(format!(
        "<g data-ole-chart-presentation=\"legacy-line\">{svg}</g>"
    ))
}
