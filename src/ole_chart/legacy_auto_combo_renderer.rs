//! 자동 눈금으로 저장한 구형 막대·꺾은선 혼합 차트(2축)의 배치와 그리기.
//!
//! 수동 눈금 차트는 `legacy_combo_renderer` 가 그대로 맡는다. 이 경로는 저장 축 범위가 없을 때만
//! 쓰며, 눈금은 자료에서 다시 계산하고 축·제목·레이블 위치는 저장 Section 과 글 상자 캐시에서
//! 얻는다. 길이 단위는 twip 이고 마지막에 `dpi / 1440` 로 환산한다.

use std::fmt::Write;

use super::legacy_column_layout::inset;
use super::legacy_presentation::{Axis, Font, Presentation, Text};
use super::svg_renderer::{escape_xml_text, font_attributes, format_axis_value};
use super::OleChart;
use crate::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use crate::renderer::TextStyle;

/// 그림자가 켜진 차트 틀이 오른쪽·아래에 남기는 두께.
const SHADOW_TWIP: f64 = 100.0;
/// 범례 표식과 글 사이, 범례 항목 사이의 간격.
const LEGEND_TEXT_GAP_TWIP: f64 = 90.0;
const LEGEND_ITEM_GAP_TWIP: f64 = 344.0;
/// 범례 Section 위끝에서 글 중심·표식 중심까지의 거리.
const LEGEND_TEXT_CENTER_TWIP: f64 = 102.0;
const LEGEND_SWATCH_CENTER_TWIP: f64 = 165.0;
/// 꺾은선 표식(정사각형)의 한 변.
const MARKER_TWIP: f64 = 80.0;
/// 축 선의 최소 두께.
const AXIS_PEN_TWIP: f64 = 20.0;

fn color(value: u32) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        value & 255,
        (value >> 8) & 255,
        (value >> 16) & 255
    )
}

/// 자료 범위를 10칸 이하로 나누는 가장 작은 1·2·5 계열 간격으로 눈금을 정하고, 최댓값 위에
/// 한 칸을 더 둔다. 막대 계열은 0 을 포함한다.
///
/// 근거: 인천세관 2013년 3월 수출입 동향(한/글 Print) — 막대 1418…1737 → 0…2000(200),
/// 4100…5512 → 0…7000(1000), 꺾은선 −9.0…14.1 → −10…20(5), −13.0…14.6 → −15…20(5).
/// 저장 눈금 레이블 캐시도 같은 최댓값(「2000」·「7000」·「20」)을 담고 있다.
pub(super) fn automatic_axis(
    values: impl Iterator<Item = f64>,
    include_zero: bool,
) -> Option<Axis> {
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for value in values.filter(|value| value.is_finite()) {
        low = low.min(value);
        high = high.max(value);
    }
    if !low.is_finite() || !high.is_finite() {
        return None;
    }
    if include_zero {
        low = low.min(0.0);
        high = high.max(0.0);
    }
    let range = if high > low {
        high - low
    } else {
        high.abs().max(1.0)
    };
    let magnitude = 10f64.powf((range / 10.0).log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0, 20.0]
        .into_iter()
        .map(|factor| factor * magnitude)
        .find(|step| range / step <= 10.0 + 1e-9)?;
    let min = (low / step + 1e-9).floor() * step;
    let max = (high / step - 1e-9).ceil() * step + step;
    let divisions = ((max - min) / step).round();
    (divisions >= 1.0 && divisions <= 100.0 && max > min).then_some(Axis {
        min,
        max,
        divisions: divisions as u16,
    })
}

pub(super) fn text_width_twip(value: &str, font: &Font) -> f64 {
    let style = TextStyle {
        font_family: font.family.clone(),
        font_size: font.size * 20.0,
        font_space_em: crate::renderer::style_resolver::declared_space_advance_em(
            &font.family,
            false,
            false,
        ),
        ..TextStyle::default()
    };
    EmbeddedTextMeasurer
        .compute_char_positions(value, &style)
        .last()
        .copied()
        .unwrap_or(0.0)
}

/// 범주 레이블을 칸 너비 안에서 공백 위치로 나눈다. 공백이 없으면 넘쳐도 한 줄이다.
fn wrap_label(value: &str, font: &Font, slot: f64) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in value.split(' ').filter(|word| !word.is_empty()) {
        match lines.last_mut() {
            Some(line) if text_width_twip(&format!("{line} {word}"), font) <= slot => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn rect_center(text: &Text, axis: usize) -> f64 {
    f64::from(text.metrics.paint_rect[axis] + text.metrics.paint_rect[axis + 2]) / 2.0
}

pub(super) fn render(
    chart: &OleChart,
    p: &Presentation,
    bounds: [f64; 4],
    dpi: f64,
) -> Option<String> {
    let [x, y, width, height] = bounds;
    if p.chart_type != 9
        || !p.automatic_axes
        || ![x, y, width, height, dpi].iter().all(|v| v.is_finite())
        || width <= 0.0
        || height <= 0.0
        || dpi <= 0.0
        || chart.series.len() != p.series.len()
        || chart.categories.is_empty()
        || chart
            .series
            .iter()
            .any(|series| series.values.len() != chart.categories.len())
        || !p.plot_section.visible
    {
        return None;
    }
    let unit = dpi / 1440.0;
    // 가는 선은 기준 장치의 한 픽셀보다 가늘어지지 않는다(막대 차트의 틀 선과 같은 계약).
    let hairline = dpi / crate::renderer::DEFAULT_DPI / unit;
    // 배치는 표시 크기에서 하고, 저장 Section 은 저장 범위에 대한 비율로 옮긴다.
    let w = width / unit;
    let h = height / unit;
    let kx = w / (p.extent[2] - p.extent[0]);
    let ky = h / (p.extent[3] - p.extent[1]);
    let category = p.labels[0].as_ref()?;
    let primary_label = p.labels[1].as_ref()?;
    let secondary_label = p.labels[2].as_ref()?;
    let label_height = f64::from(category.metrics.extent[1]);
    let value_height = f64::from(primary_label.metrics.extent[1]);
    if label_height <= 0.0 || value_height <= 0.0 {
        return None;
    }
    let axis_for = |secondary: bool| {
        automatic_axis(
            chart
                .series
                .iter()
                .zip(&p.series)
                .filter(|(_, style)| style.secondary == secondary)
                .flat_map(|(series, _)| series.values.iter().copied()),
            p.series
                .iter()
                .any(|style| style.secondary == secondary && style.selectors[9] == 1),
        )
    };
    let axes = [axis_for(false)?, axis_for(true)?];

    let margin = inset(&p.plot_section);
    let section = [
        p.plot_section.rect[0] * kx,
        h - p.plot_section.rect[3] * ky,
        p.plot_section.rect[2] * kx,
        h - p.plot_section.rect[1] * ky,
    ];
    // 축 바깥 점유는 축 제목이 있으면 제목 상자, 없으면 눈금 레이블 상자의 바깥 변이다.
    let outer = |title: Option<&Text>, label: &Text, edge: usize| {
        let value = title
            .filter(|title| title.metrics.cache_valid && !title.value.is_empty())
            .map_or(label.metrics.paint_rect[edge], |title| {
                title.metrics.paint_rect[edge]
            });
        f64::from(value).abs()
    };
    let left = section[0] + margin + outer(p.axis_titles[1].as_ref(), primary_label, 0);
    let right = section[2] - margin - outer(p.axis_titles[2].as_ref(), secondary_label, 2);
    let top = section[1] + margin + value_height / 2.0;
    // 범주 레이블 줄 수는 저장 칸 너비(캐시 상자 너비)로 예약하고, 그릴 때는 실제 칸 너비로 나눈다.
    let cached_slot = f64::from(category.metrics.rect[2] - category.metrics.rect[0]);
    let reserved_lines = chart
        .categories
        .iter()
        .map(|label| wrap_label(label, &category.font, cached_slot).len())
        .max()
        .unwrap_or(1);
    let label_top = -f64::from(category.metrics.paint_rect[3]);
    let bottom = section[3] - margin - label_top - label_height * reserved_lines as f64;
    if ![left, right, top, bottom].iter().all(|v| v.is_finite()) || right <= left || bottom <= top {
        return None;
    }
    let plot_w = right - left;
    let plot_h = bottom - top;
    let slot = plot_w / chart.categories.len() as f64;
    let position =
        |value: f64, axis: Axis| bottom - (value - axis.min) / (axis.max - axis.min) * plot_h;

    let mut svg = format!(
        "<svg x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {w} {h}\" overflow=\"hidden\" data-ole-chart-presentation=\"legacy-mixed-automatic\">"
    );
    // 틀과 그림자.
    let shadow = p
        .backdrop
        .as_ref()
        .filter(|backdrop| backdrop.shadow_enabled)
        .map_or(0.0, |_| SHADOW_TWIP);
    if let Some(backdrop) = p.backdrop.as_ref() {
        if shadow > 0.0 {
            let _ = write!(
                svg,
                "<path d=\"M{} {shadow}H{w}V{h}H{shadow}V{}H{}Z\" fill=\"black\"/>",
                w - shadow,
                h - shadow,
                w - shadow
            );
        }
        let fill = if backdrop.fill_kind == 1 {
            color(backdrop.fill_color)
        } else {
            "none".to_owned()
        };
        let stroke = if backdrop.frame_enabled {
            format!(
                " stroke=\"{}\" stroke-width=\"{}\"",
                color(backdrop.frame_color),
                super::svg_renderer::chart_frame_device_stroke_width(backdrop.frame_width, dpi)
                    .max(dpi / crate::renderer::DEFAULT_DPI)
                    / unit
            )
        } else {
            String::new()
        };
        let _ = write!(
            svg,
            "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" fill=\"{fill}\"{stroke}/>",
            w - shadow,
            h - shadow
        );
    }
    let font = |font: &Font| font_attributes(Some(font), 1440.0, "");
    // 범례.
    if let (Some(legend_font), Some(section)) = (p.legend_font.as_ref(), p.legend_section.as_ref())
    {
        if section.visible && p.series.iter().all(|series| series.legend.is_some()) {
            let swatch = p
                .series
                .iter()
                .filter_map(|series| series.legend.as_ref())
                .map(|text| f64::from(text.metrics.extent[1]))
                .fold(0.0, f64::max);
            let widths: Vec<f64> = p
                .series
                .iter()
                .filter_map(|series| series.legend.as_ref())
                .map(|text| f64::from(text.metrics.extent[0]))
                .collect();
            let total = widths.iter().sum::<f64>()
                + (swatch + LEGEND_TEXT_GAP_TWIP) * widths.len() as f64
                + LEGEND_ITEM_GAP_TWIP * (widths.len() - 1) as f64;
            let frame = p.backdrop.as_ref().map_or(0.0, |b| b.frame_width);
            // 범례는 위끝에서 잰 절대 거리로 놓인다(저장 범위 높이 − 저장 위변).
            let section_top = p.extent[3] - p.extent[1] - section.rect[3];
            let mut cursor = (w - shadow) / 2.0 - total / 2.0 - frame;
            let text_y = section_top + LEGEND_TEXT_CENTER_TWIP;
            let swatch_y = section_top + LEGEND_SWATCH_CENTER_TWIP;
            let attrs = font(legend_font);
            for (style, text_width) in p.series.iter().zip(&widths) {
                if style.selectors[9] == 1 {
                    let _ = write!(
                        svg,
                        "<rect x=\"{cursor}\" y=\"{}\" width=\"{swatch}\" height=\"{swatch}\" fill=\"{}\"/>",
                        swatch_y - swatch / 2.0,
                        color(style.fill)
                    );
                } else {
                    let _ = write!(
                        svg,
                        "<path d=\"M{cursor} {swatch_y}H{}\" stroke=\"{}\" stroke-width=\"{}\"/><rect x=\"{}\" y=\"{}\" width=\"{MARKER_TWIP}\" height=\"{MARKER_TWIP}\" fill=\"{}\"/>",
                        cursor + swatch,
                        color(style.color),
                        style.width,
                        cursor + swatch / 2.0 - MARKER_TWIP / 2.0,
                        swatch_y - MARKER_TWIP / 2.0,
                        color(style.color)
                    );
                }
                let label = style.legend.as_ref()?;
                let _ = write!(
                    svg,
                    "<text x=\"{}\" y=\"{text_y}\" {attrs} dominant-baseline=\"central\">{}</text>",
                    cursor + swatch + LEGEND_TEXT_GAP_TWIP,
                    escape_xml_text(&label.value)
                );
                cursor += swatch + LEGEND_TEXT_GAP_TWIP + text_width + LEGEND_ITEM_GAP_TWIP;
            }
        }
    }
    // 주 눈금선과 눈금 레이블.
    let pen = p.axis_styles[1].pen.width.max(AXIS_PEN_TWIP);
    let grid = p.axis_styles[1].major_grid;
    let tick = p.axis_styles[1].tick_length / 2.0;
    for (side, axis) in axes.iter().copied().enumerate() {
        let label = if side == 0 {
            primary_label
        } else {
            secondary_label
        };
        let axis_x = if side == 0 { left } else { right };
        let attrs = font(&label.font);
        for index in 0..=axis.divisions {
            let value =
                axis.min + (axis.max - axis.min) * f64::from(index) / f64::from(axis.divisions);
            let ty = position(value, axis);
            if side == 0 && grid.enabled {
                let _ = write!(
                    svg,
                    "<path d=\"M{left} {ty}H{right}\" stroke=\"{}\" stroke-width=\"{}\"/>",
                    color(grid.color),
                    grid.width.max(hairline)
                );
            }
            let _ = write!(
                svg,
                "<path d=\"M{} {ty}H{}\" stroke=\"black\" stroke-width=\"{pen}\"/>",
                axis_x - tick,
                axis_x + tick
            );
            let _ = write!(
                svg,
                "<text x=\"{}\" y=\"{ty}\" {attrs} text-anchor=\"middle\" dominant-baseline=\"central\">{}</text>",
                axis_x + rect_center(label, 0),
                format_axis_value(value)
            );
        }
    }
    // 축 제목.
    for (index, axis_x) in [(1usize, left), (2usize, right)] {
        let Some(title) = p.axis_titles[index]
            .as_ref()
            .filter(|title| title.metrics.cache_valid && !title.value.is_empty())
        else {
            continue;
        };
        let (tx, anchor) = match title.metrics.horizontal {
            0 => (f64::from(title.metrics.paint_rect[0]), "start"),
            1 => (f64::from(title.metrics.paint_rect[2]), "end"),
            _ => (rect_center(title, 0), "middle"),
        };
        let _ = write!(
            svg,
            "<text x=\"{}\" y=\"{}\" {} text-anchor=\"{anchor}\" dominant-baseline=\"central\">{}</text>",
            axis_x + tx,
            (top + bottom) / 2.0,
            font(&title.font),
            escape_xml_text(&title.value)
        );
    }
    // 범주 레이블.
    if p.axis_styles[0].labels_visible {
        let attrs = font(&category.font);
        for (index, label) in chart.categories.iter().enumerate() {
            let center = left + (index as f64 + 0.5) * slot;
            for (line, value) in wrap_label(label.trim(), &category.font, slot)
                .iter()
                .enumerate()
            {
                let _ = write!(
                    svg,
                    "<text x=\"{center}\" y=\"{}\" {attrs} text-anchor=\"middle\" dominant-baseline=\"central\">{}</text>",
                    bottom + label_top + label_height * (line as f64 + 0.5),
                    escape_xml_text(value)
                );
            }
        }
    }
    // 막대.
    let bars = p.series.iter().filter(|s| s.selectors[9] == 1).count();
    let bar_w = slot / (bars as f64 + (bars.max(1) - 1) as f64 * p.bar_gap + p.x_gap);
    let mut bar_slot = 0usize;
    for (series, style) in chart.series.iter().zip(&p.series) {
        if style.selectors[9] != 1 {
            continue;
        }
        let axis = axes[usize::from(style.secondary)];
        let baseline = position(0.0_f64.clamp(axis.min, axis.max), axis);
        for (index, value) in series.values.iter().copied().enumerate() {
            if !value.is_finite() {
                continue;
            }
            let end = position(value.clamp(axis.min, axis.max), axis);
            let bx = left
                + index as f64 * slot
                + bar_w * p.x_gap / 2.0
                + bar_slot as f64 * bar_w * (1.0 + p.bar_gap);
            let _ = write!(
                svg,
                "<rect x=\"{bx}\" y=\"{}\" width=\"{bar_w}\" height=\"{}\" fill=\"{}\"/>",
                end.min(baseline),
                (end - baseline).abs(),
                color(style.fill)
            );
        }
        bar_slot += 1;
    }
    // 축 선은 막대 위에 그린다.
    let _ = write!(
        svg,
        "<path d=\"M{left} {top}V{bottom}M{right} {top}V{bottom}M{} {bottom}H{}\" fill=\"none\" stroke=\"black\" stroke-width=\"{pen}\"/>",
        left - tick,
        right + tick
    );
    // 꺾은선과 표식.
    for (series, style) in chart.series.iter().zip(&p.series) {
        if style.selectors[9] != 6 {
            continue;
        }
        let axis = axes[usize::from(style.secondary)];
        let mut path = String::new();
        let mut markers = String::new();
        let mut connected = false;
        for (index, value) in series.values.iter().copied().enumerate() {
            if !value.is_finite() {
                connected = false;
                continue;
            }
            let vx = left + (index as f64 + 0.5) * slot;
            let vy = position(value, axis);
            let _ = write!(path, "{}{vx} {vy}", if connected { 'L' } else { 'M' });
            let _ = write!(
                markers,
                "<rect x=\"{}\" y=\"{}\" width=\"{MARKER_TWIP}\" height=\"{MARKER_TWIP}\" fill=\"{}\"/>",
                vx - MARKER_TWIP / 2.0,
                vy - MARKER_TWIP / 2.0,
                color(style.color)
            );
            connected = true;
        }
        let _ = write!(
            svg,
            "<path d=\"{path}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"miter\"/>{markers}",
            color(style.color),
            style.width.max(1.0)
        );
    }
    svg.push_str("</svg>");
    Some(svg)
}
