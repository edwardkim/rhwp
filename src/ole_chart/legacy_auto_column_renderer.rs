//! 자동 범위의 2D 막대 차트는 저장 Section과 실제 글꼴의 크기를 함께 사용한다.
use std::fmt::Write;

use super::legacy_auto_combo_renderer::text_width_twip;
use super::legacy_column_layout::{
    inset, tick_sides, SECTION_EXTERNAL_TWIP, SECTION_INTERNAL_TWIP, SECTION_PADDING_TWIP,
};
use super::legacy_presentation::{Font, Pen, Presentation};
use super::svg_renderer::{
    chart_frame_device_stroke_width, escape_xml_text, font_attributes, format_axis_value,
    series_fill,
};
use super::OleChart;

pub(super) fn rgb(value: u32) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        value & 255,
        (value >> 8) & 255,
        (value >> 16) & 255
    )
}

fn plain(font: &Font) -> bool {
    font.style == 0 && font.effects == 0
}

pub(super) fn line(svg: &mut String, bounds: [f64; 4], pen: Pen, dpi: f64, axis: bool) {
    let [x1, y1, x2, y2] = bounds;
    if !pen.enabled {
        return;
    }
    let mut width = chart_frame_device_stroke_width(pen.width, dpi).max(dpi / 96.0);
    if axis {
        width = width.max(pen.width * dpi / 1440.0);
    }
    let _=write!(svg,"<path d=\"M{x1:.4} {y1:.4}L{x2:.4} {y2:.4}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{width:.4}\" shape-rendering=\"crispEdges\"/>",rgb(pen.color));
}

pub(super) fn text(svg: &mut String, value: &str, x: f64, y: f64, attrs: &str, anchor: &str) {
    let _=write!(svg,"<text x=\"{x:.4}\" y=\"{y:.4}\" {attrs} text-anchor=\"{anchor}\" dominant-baseline=\"central\" xml:space=\"preserve\">{}</text>",escape_xml_text(value));
}

// 범주 이름이 한 칸에 들어가지 않으면 각 어절을 한 줄로 놓는다.
fn category_lines<'a>(value: &'a str, font: &Font, slot: f64, unit: f64) -> Vec<&'a str> {
    if text_width_twip(value, font) * unit <= slot {
        vec![value]
    } else {
        value.split_whitespace().collect()
    }
}

// 각주 텍스트는 한글 음절과 영문 어절 경계에서 현재 폭으로 줄을 나눈다.
fn footnote_advance_twip(ch: char, font: &Font) -> f64 {
    // 차트의 VtFont는 본문 조판의 문장부호 폭 정규화 없이 원 프로그램의 전진을 사용한다.
    // 휴먼명조의 한자 없는 슬롯도 독립 Print에서는 전각 빈 자리를 차지한다.
    if let Some(metric) =
        crate::renderer::font_metrics_data::find_metric(&font.family, false, false)
    {
        let metric = metric.metric;
        if let Some(width) = metric.get_width(ch) {
            return f64::from(width) * font.size * 20.0 / f64::from(metric.em_size);
        }
        if font.family == "휴먼명조" && ('\u{3400}'..='\u{9fff}').contains(&ch) {
            return font.size * 20.0;
        }
    }
    let mut buf = [0u8; 4];
    text_width_twip(ch.encode_utf8(&mut buf), font)
}

fn footnote_lines(value: &str, font: &Font, width: f64, unit: f64) -> Vec<String> {
    let mut result = Vec::new();
    let mut line = String::new();
    let mut word = String::new();
    let mut push = |token: &str, line: &mut String| {
        if !line.is_empty()
            && line
                .chars()
                .chain(token.chars())
                .map(|ch| footnote_advance_twip(ch, font))
                .sum::<f64>()
                * unit
                > width
        {
            result.push(line.trim_end().to_owned());
            line.clear();
        }
        if !line.is_empty() || !token.trim().is_empty() {
            line.push_str(token);
        }
    };
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '\'' | '-' | ';' | '.' | ',') {
            word.push(ch);
        } else {
            if !word.is_empty() {
                push(&word, &mut line);
                word.clear();
            }
            let mut buf = [0u8; 4];
            push(ch.encode_utf8(&mut buf), &mut line);
        }
    }
    if !word.is_empty() {
        push(&word, &mut line);
    }
    if !line.trim().is_empty() {
        result.push(line.trim_end().to_owned());
    }
    result
}

pub(super) fn render(
    chart: &OleChart,
    p: &Presentation,
    width: f64,
    height: f64,
    dpi: f64,
) -> Option<String> {
    if p.chart_type != 1
        || !p.automatic_axes
        || p.title.is_some()
        || p.series.len() != chart.series.len()
        || chart.categories.is_empty()
        || p.series.is_empty()
        || p.series.iter().any(|s| s.secondary)
        || ![width, height, dpi]
            .iter()
            .all(|v| v.is_finite() && *v > 0.0)
        || chart.series.iter().any(|s| {
            s.values.len() != chart.categories.len()
                || s.values.iter().any(|v| !v.is_finite() || *v < 0.0)
        })
    {
        return None;
    }
    let note = match (&p.footnote, &p.footnote_section) {
        (Some(t), Some(s))
            if s.visible
                && matches!(s.location, 5 | 8)
                && plain(&t.font)
                && t.value.len() <= 4096 =>
        {
            Some((t, s))
        }
        (None, Some(s)) if !s.visible => None,
        _ => return None,
    };
    if p.plot_section.location != 1
        || !p.plot_section.visible
        || !p.axis_styles[0].labels_visible
        || p.axis_styles.iter().any(|s| s.minor_grid.enabled)
    {
        return None;
    }
    let category = p.labels[0].as_ref()?;
    let value = p.labels[1].as_ref()?;
    let axis_title = p.axis_titles[1].as_ref()?;
    if !plain(&category.font)
        || !plain(&value.font)
        || !plain(&axis_title.font)
        || !value.metrics.cache_valid
        || !axis_title.metrics.cache_valid
    {
        return None;
    }
    // #10890: 숨긴 축 제목에도 기본 문자열과 크기는 남지만 배치 원점은 없다.
    // 제목·각주가 없는 기본형은 축 글꼴과 오른쪽 범례의 실제 점유를 예약한다.
    let untitled = note.is_none();
    if untitled
        && (p
            .axis_titles
            .iter()
            .take(2)
            .flatten()
            .any(|t| t.metrics.rect[..2] != [0, 0])
            || p.series
                .iter()
                .any(|s| s.point_labels.iter().any(Option::is_some))
            || !p.axis_styles[1].labels_visible
            || p.legend_font.is_none()
            || !category.metrics.cache_valid
            || !matches!(p.axis_styles[1].tick_count, 1..=100))
    {
        return None;
    }
    let max = value.numeric_value?;
    if value.value.parse::<f64>().ok() != Some(max) {
        return None;
    }
    if !max.is_finite()
        || max <= 0.0
        || chart
            .series
            .iter()
            .flat_map(|s| s.values.iter())
            .any(|v| *v > max)
    {
        return None;
    }
    let unit = dpi / 1440.0;
    let backdrop = p.backdrop.as_ref()?;
    if backdrop.shadow_enabled || !matches!(backdrop.fill_kind, 0 | 1) {
        return None;
    }
    let frame = if backdrop.frame_enabled {
        backdrop.frame_width
    } else {
        0.0
    };
    let ext = SECTION_EXTERNAL_TWIP;
    let margin = inset(&p.plot_section);
    let sx = width / (p.extent[2] - p.extent[0]);
    let sy = height / (p.extent[3] - p.extent[1]);
    let section = [
        (p.plot_section.rect[0] - p.extent[0]) * sx,
        (p.extent[3] - p.plot_section.rect[3]) * sy,
        (p.plot_section.rect[2] - p.extent[0]) * sx,
        (p.extent[3] - p.plot_section.rect[1]) * sy,
    ];
    let legend_width = if let Some(font) = p.legend_font.as_ref() {
        let sec = p.legend_section.as_ref()?;
        if !plain(font) || sec.location != 4 || !sec.visible {
            return None;
        }
        sec.rect[2] - sec.rect[0]
    } else {
        0.0
    };
    let value_size = value.font.size * dpi / 72.0;
    let category_size = category.font.size * dpi / 72.0;
    let title_width = (f64::from(axis_title.metrics.extent[0]) * unit)
        .max(text_width_twip(&axis_title.value, &axis_title.font) * unit);
    let mut value_space = -f64::from(value.metrics.paint_rect[0]) * unit;
    if value.metrics.paint_rect[2] < 0 {
        value_space = value_space.max(
            text_width_twip(&value.value, &value.font) * unit
                + f64::from(value.metrics.margin) * unit,
        );
    }
    let mut left =
        section[0] + margin * unit + title_width + value_space + (frame + ext + margin) * unit;
    let mut right = width
        - (frame
            + ext
            + margin
            + if legend_width > 0.0 {
                ext + legend_width
            } else {
                0.0
            })
            * unit;
    let mut top = section[1] + margin * unit + value_size * 0.575;
    let mut tick_center = 225.0 * unit;
    if untitled {
        let gap = -f64::from(value.metrics.paint_rect[2]) * unit;
        if gap < 0.0 {
            return None;
        }
        // 값 레이블의 저장 사각형 폭은 원래 장치의 캐시다. 현재 크기는 글꼴에서 구한다.
        let width = text_width_twip(&value.value, &value.font) * unit;
        tick_center = gap + width / 2.0;
        let pad = (frame + ext + margin) * unit;
        left = pad + width + gap;
        top = pad + value_size * 1.25 / 2.0;
    }
    let slot = (right - left) / chart.categories.len() as f64;
    if slot <= 0.0 {
        return None;
    }
    let labels: Vec<_> = chart
        .categories
        .iter()
        .map(|label| category_lines(label, &category.font, slot, unit))
        .collect();
    let longest = labels.iter().map(Vec::len).max()?;
    let category_step = category_size * 1.3;
    let category_gap = SECTION_INTERNAL_TWIP * unit;
    let section_bottom = if untitled {
        height - (frame + ext) * unit
    } else {
        section[3]
    };
    let mut bottom = section_bottom
        - margin * unit
        - category_gap
        - category_size
        - category_step * (longest.saturating_sub(1)) as f64;
    let divisions = if untitled {
        usize::from(p.axis_styles[1].tick_count)
    } else {
        ((bottom - top) / (2.0 * value_size))
            .floor()
            .clamp(4.0, 10.0) as usize
    };
    let axes_visible = (bottom - top) / divisions as f64 >= value_size * 1.15;
    if !axes_visible {
        let pad = 100.0 * unit;
        left = section[0] + margin * unit + pad;
        right -= pad;
        top = section[1] + margin * unit + pad;
        bottom = section[3] - margin * unit - pad;
    }
    if !(right > left && bottom > top) {
        return None;
    }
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
        let _=write!(svg,"<rect x=\"{:.4}\" y=\"{:.4}\" width=\"{:.4}\" height=\"{:.4}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{stroke:.4}\" shape-rendering=\"crispEdges\"/>",stroke/2.0,stroke/2.0,width-stroke,height-stroke,rgb(backdrop.frame_color));
    }
    let slot = (right - left) / chart.categories.len() as f64;
    let y = |number: f64| bottom - (bottom - top) * number / max;
    let vp = p.axis_styles[1];
    let hp = p.axis_styles[0];
    if axes_visible {
        let attrs = font_attributes(Some(&value.font), dpi, "");
        for i in 0..=divisions {
            let number = max * i as f64 / divisions as f64;
            let yy = y(number);
            line(&mut svg, [left, yy, right, yy], vp.major_grid, dpi, false);
            let (inside, outside) = tick_sides(vp.tick_style, vp.tick_length * unit)?;
            line(
                &mut svg,
                [left - outside, yy, left + inside, yy],
                vp.pen,
                dpi,
                true,
            );
            text(
                &mut svg,
                &format_axis_value(number),
                left - tick_center,
                yy,
                &attrs,
                "middle",
            );
        }
        line(&mut svg, [left, top, left, bottom], vp.pen, dpi, true);
        line(&mut svg, [left, bottom, right, bottom], hp.pen, dpi, true);
        if !untitled {
            text(
                &mut svg,
                &axis_title.value,
                section[0] + margin * unit + title_width / 2.0,
                (top + bottom) / 2.0,
                &font_attributes(Some(&axis_title.font), dpi, ""),
                "middle",
            );
        }
        let attrs = font_attributes(Some(&category.font), dpi, "");
        for (index, label) in labels.iter().enumerate() {
            let x = left + (index as f64 + 0.5) * slot;
            for (row, value) in label.iter().enumerate() {
                text(
                    &mut svg,
                    value,
                    x,
                    bottom + category_gap + category_size * 0.35 + row as f64 * category_step,
                    &attrs,
                    "middle",
                );
            }
        }
    }
    let count = chart.series.len();
    let bar = slot / (count as f64 + (count - 1) as f64 * p.bar_gap + p.x_gap);
    for (index, series) in chart.series.iter().enumerate() {
        let style = &p.series[index];
        for (position, number) in series.values.iter().copied().enumerate() {
            let x = left
                + position as f64 * slot
                + bar * p.x_gap / 2.0
                + index as f64 * bar * (1.0 + p.bar_gap);
            let yy = y(number);
            let _=write!(svg,"<rect x=\"{x:.4}\" y=\"{yy:.4}\" width=\"{bar:.4}\" height=\"{:.4}\" fill=\"{}\"/>",bottom-yy,series_fill(Some(p),index));
            if let Some(Some(label)) = style.point_labels.get(position) {
                if !(label.position == Some(1)
                    || (label.position.is_none()
                        && !axes_visible
                        && label.text.metrics.cache_valid))
                    || !plain(&label.text.font)
                    || label.text.value.parse::<f64>().ok() != Some(number)
                {
                    return None;
                }
                let size = label.text.font.size * dpi / 72.0;
                text(
                    &mut svg,
                    &label.text.value,
                    x + bar / 2.0,
                    yy - SECTION_PADDING_TWIP * unit - size / 2.0,
                    &font_attributes(Some(&label.text.font), dpi, ""),
                    "middle",
                );
            }
        }
    }
    if let Some(font) = p.legend_font.as_ref() {
        let marker = p
            .series
            .iter()
            .filter_map(|s| s.legend.as_ref())
            .map(|t| f64::from(t.metrics.extent[1]) * unit)
            .fold(0.0, f64::max);
        if marker <= 0.0 {
            return None;
        }
        let x = right + (ext + 100.0) * unit + if axes_visible { 0.0 } else { 100.0 * unit };
        let step = marker * 1.5;
        let center = (section[1] + section[3]) / 2.0 - SECTION_PADDING_TWIP * unit * 0.67;
        let attrs = font_attributes(Some(font), dpi, "");
        for (index, series) in p.series.iter().enumerate() {
            let yy = center + (index as f64 - (p.series.len() - 1) as f64 / 2.0) * step;
            let _=write!(svg,"<rect x=\"{x:.4}\" y=\"{:.4}\" width=\"{marker:.4}\" height=\"{marker:.4}\" fill=\"{}\"/>",yy-marker/2.0,series_fill(Some(p),index));
            text(
                &mut svg,
                &series.legend.as_ref()?.value,
                x + marker + (SECTION_PADDING_TWIP + 30.0) * unit,
                if untitled {
                    // 자동 오른쪽 범례의 텍스트는 표식의 윗변에 붙이고 첫 행의 내부 여백을 뺀다.
                    yy - (marker - font.size * dpi / 72.0) / 2.0
                        - if index == 0 {
                            SECTION_PADDING_TWIP * unit
                        } else {
                            0.0
                        }
                } else {
                    yy
                },
                &attrs,
                "start",
            );
        }
    }
    let Some((footnote, footnote_section)) = note else {
        return Some(svg);
    };
    let x = (footnote_section.rect[0] - p.extent[0]) * sx + (frame + ext) * unit;
    let foot_size = footnote.font.size * dpi / 72.0;
    let step = foot_size * 1.2;
    let lines = footnote_lines(&footnote.value, &footnote.font, width - 2.0 * x, unit);
    let attrs = font_attributes(Some(&footnote.font), dpi, "");
    let section_bottom = (p.extent[3] - footnote_section.rect[1]) * sy;
    let first = section_bottom - foot_size * 1.4 - step * (lines.len().saturating_sub(1)) as f64;
    for (index, line) in lines.iter().enumerate() {
        let mut positions = String::new();
        let mut paint = String::new();
        let mut cursor = x;
        for ch in line.chars() {
            let _ = write!(positions, "{cursor:.4} ");
            // HMKMM 원본에는 한자 슬롯의 잉크가 없으므로 대체 글꼴을 통해 전체 줄의
            // 모양을 변경하지 않는다. 원문 값은 차트 IR과 저장 자료에 그대로 있다.
            paint.push(
                if footnote.font.family == "휴먼명조" && ('\u{3400}'..='\u{9fff}').contains(&ch)
                {
                    '\u{3000}'
                } else {
                    ch
                },
            );
            let width = footnote_advance_twip(ch, &footnote.font) * unit;
            let device_unit = dpi / 600.0;
            cursor += (width / device_unit).round() * device_unit;
        }
        let yy = first + index as f64 * step;
        let _ = write!(svg, "<text x=\"{}\" y=\"{yy:.4}\" {attrs} text-anchor=\"start\" dominant-baseline=\"central\" xml:space=\"preserve\">{}</text>", positions.trim_end(), escape_xml_text(&paint));
    }
    Some(svg)
}
