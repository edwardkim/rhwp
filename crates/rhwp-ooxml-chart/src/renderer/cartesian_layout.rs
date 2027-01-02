//! 차트의 축 범위·글줄 예약을 측정과 표시가 같은 값으로 소비한다.

use super::*;

/// 차트의 기본 안쪽 여백은 기본 글자 크기의 물리 단위다.
/// 축 글자를 확대해도 프레임과 마지막 범주 글줄 사이의 여백은 변하지 않는다.
pub(super) const FRAME_PAD: f64 = hancom_default::LABEL_PT * PX_PER_PT;
pub(super) const TICK_GAP: f64 = FRAME_PAD * 0.25;

/// 두 축 모두 눈금 표시를 끈 가로 막대. 범주 라벨은 눈금 길이만큼 축에 붙는다.
///
/// 문서 #800 11쪽 Print(가로 100% 누적, 9pt): 축 왼쪽은 라벨 폭 + 24.9px, 축 오른쪽은 끝 라벨의
/// 반 + 11.8px 다.
pub(super) fn bar_axes_are_tickless(chart: &OoxmlChart) -> bool {
    [AxisPos::Left, AxisPos::Bottom]
        .iter()
        .all(|pos| axis_at(chart, *pos).major_tick_mark == TickMark::None)
}

pub(super) fn title_height(chart: &OoxmlChart, has_title: bool) -> f64 {
    let horizontal = chart.chart_type == OoxmlChartType::Bar && !chart.is_combo() && !chart.is_3d;
    if !has_title {
        // 제목이 없으면 제목 글줄을 만들지 않는다. 프레임 안쪽 여백과
        // 세로 값축의 최상단 라벨 반 줄만 남긴다.
        return if horizontal && !chart.implicit_style {
            // 제목 없는 명시 스타일 가로 막대의 독립 2020 Print는 8px를 예약한다.
            FRAME_PAD * 0.6
        } else {
            FRAME_PAD
                + if horizontal {
                    0.0
                } else {
                    label_font_px(chart) * 0.5
                }
        };
    }
    let text = title_font_px(chart) * 1.2 + if horizontal { 0.0 } else { TICK_GAP };
    // 세로 값축의 최상단 숫자는 격자 밖으로 반 줄을 차지한다.
    // 가로 차트의 범주 라벨은 각 밴드 안에 있으므로 같은 공간을 예약하지 않는다.
    FRAME_PAD
        + if horizontal && chart.implicit_style {
            axis_label_font_px(chart, &axis_at(chart, AxisPos::Bottom))
        } else {
            FRAME_PAD
        }
        + text.max(FRAME_PAD * 1.2)
        + if horizontal {
            0.0
        } else {
            label_font_px(chart) * 0.5
        }
}

pub(super) fn category_text_bottom(font: f64) -> f64 {
    font * 2.0 + TICK_GAP
}

#[derive(Clone, Copy)]
pub(super) struct ValueScale {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

const MAX_TICK_INTERVALS: f64 = 2000.0;

/// 측정과 표시가 같은 유효 눈금을 순회한다.
pub(super) fn tick_intervals(min: f64, max: f64, step: f64) -> usize {
    if step > 0.0 {
        (((max - min) / step) + 1e-9)
            .floor()
            .clamp(0.0, MAX_TICK_INTERVALS) as usize
    } else {
        0
    }
}

impl ValueScale {
    fn from_tuple((min, max, step): (f64, f64, f64)) -> Self {
        Self { min, max, step }
    }

    pub fn tuple(self) -> (f64, f64, f64) {
        (self.min, self.max, self.step)
    }

    /// 원점 밖 값의 포함 여부와 축선 위치는 같은 범위에서 결정한다.
    pub fn zero_fraction(self) -> f64 {
        if self.max > self.min {
            (0.0_f64.clamp(self.min, self.max) - self.min) / (self.max - self.min)
        } else {
            0.0
        }
    }

    pub fn label_width(
        self,
        chart: &OoxmlChart,
        group: u8,
        measure: &dyn Fn(&str, f64, &str) -> f64,
    ) -> f64 {
        let horizontal = chart.chart_type == OoxmlChartType::Bar && !chart.is_combo();
        let axis = axis_at(
            chart,
            if group == 1 {
                AxisPos::Right
            } else if horizontal {
                AxisPos::Bottom
            } else {
                AxisPos::Left
            },
        );
        let fmt = axis.format_code.as_deref().or_else(|| {
            chart
                .series
                .iter()
                .find(|s| s.axis_group == group)
                .and_then(|s| s.format_code.as_deref())
        });
        let fmt = if chart.chart_type == OoxmlChartType::Scatter {
            None
        } else {
            fmt
        };
        let font = axis_label_font_px(chart, &axis);
        let family = chart.text_font_family.as_deref().unwrap_or("sans-serif");
        let steps = tick_intervals(self.min, self.max, self.step);
        let percent = chart.grouping == BarGrouping::PercentStacked
            || (chart.chart_type == OoxmlChartType::Line
                && chart.line_grouping == BarGrouping::PercentStacked);
        (0..=steps)
            .map(|i| {
                let value = self.min + i as f64 * self.step;
                let decimal = chart.chart_type == OoxmlChartType::Scatter
                    || (self.step - self.step.round()).abs() > 1e-9;
                let text = format_grid_value(value, fmt, percent, decimal);
                measure(&text, font, family)
            })
            .fold(0.0, f64::max)
    }
}

/// 양수 값이 최댓값 근처에 몰려 있으면 한컴 자동 축은 0이 아닌 값에서 시작한다.
///
/// 웹한글기안기 실측(묶은 세로 막대, 값만 바꾼 합성 문서):
/// - 값이 모두 같거나 `(최대-최소)/최대 >= 0.2` 이면 0부터 시작한다
///   (16,20→0~25, 80,100→0~150, 3,3→0~4). 엑셀의 1/6 기준과 다르다(83,100→70~110).
/// - 그 밖에는 `최소 - 최대×0.1` 을 눈금 단위로 내린 값에서 시작한다
///   (2.9,3→2.6, 4.65,4.95→4, 19,20→17, 차트 높이를 바꿔도 시작값은 같음).
/// - 최댓값이 100 이상이고 `(최대-최소)/최대 < 1/6` 이면 시작값을 최솟값 바로 아래로
///   붙인다(`최소 - 차이×0.05`; 99,100→98.5, 190,200→185, 950,980→940).
fn positive_axis_floor(data_min: f64, max: f64) -> Option<f64> {
    if !(data_min > 0.0 && max > data_min) {
        return None;
    }
    let spread = max - data_min;
    let ratio = spread / max;
    if ratio >= 0.2 {
        None
    } else if max >= 100.0 && ratio < 1.0 / 6.0 {
        Some(data_min - spread * 0.05)
    } else {
        Some(data_min - max * 0.1)
    }
}

/// 바닥값을 정한 양수 축은 최댓값 아래로 이 칸 수보다 적게 남으면 한 칸 더 내린다.
/// 데스크톱 한컴 2020 Print 에서 남는 칸이 3.2 이면 내리고(9.6,10.1→8~10.5)
/// 3.4 이면 그대로 둔다(9.7,10.2→8.5~10.5).
const FLOOR_MIN_STEPS_BELOW_MAX: f64 = 3.3;

/// 주어진 단위로 만든 자동 축. `floor` 가 있으면 그 값에서, 없으면 0(또는 음수 최솟값)에서 시작한다.
fn scale_with_step(floor: Option<f64>, min: f64, max: f64, span: f64, step: f64) -> ValueScale {
    scale_with_floor_steps(floor, min, max, span, step, FLOOR_MIN_STEPS_BELOW_MAX)
}

fn scale_with_floor_steps(
    floor: Option<f64>,
    min: f64,
    max: f64,
    span: f64,
    step: f64,
    minimum_steps: f64,
) -> ValueScale {
    if let Some(floor) = floor {
        let top = (max / step - 1e-9).ceil() * step;
        let bottom = (floor / step + 1e-9).floor() * step;
        let lowest = ((max - step * minimum_steps) / step + 1e-9).floor() * step;
        return ValueScale {
            min: bottom.min(lowest),
            max: if top - max <= step * (0.2 + 1e-9) {
                top + step
            } else {
                top
            },
            step,
        };
    }
    // 0(또는 음수 최솟값)에서 시작하는 자동 축의 끝은 최댓값에 범위의 5% 를 더해 단위로 올린다.
    // 데스크톱 한컴 2020 Print: 누적 최댓값 9.5 는 0~10(2 단위, `samples/issue5447`). 10% 면 10.45 가
    // 12 로 올라가 2 단위 6칸이 칸 수 한도를 넘고 5 단위(0~15)가 된다. `automatic_scale` 문서의 실측
    // (1,5→0~6, 3,3→0~4·0~3.5, 2,4.5→0~5)은 5% 에서도 같다.
    let padding = span * 0.05;
    ValueScale {
        min: if min < 0.0 {
            ((min - padding) / step).floor() * step
        } else {
            0.0
        },
        max: if max > 0.0 {
            ((max + padding) / step).ceil() * step
        } else {
            0.0
        },
        step,
    }
}

/// 1·2·5 단위를 작은 것부터 늘어놓는다. `span` 을 천 칸으로 나눈 크기에서 시작한다.
fn nice_steps(span: f64) -> impl Iterator<Item = f64> {
    let start = 10.0_f64.powf((span / 1000.0).log10().floor());
    (0..30).flat_map(move |exp| {
        let magnitude = start * 10.0_f64.powi(exp);
        [1.0, 2.0, 5.0].into_iter().map(move |n| n * magnitude)
    })
}

/// 값축 자동 범위와 단위.
///
/// 세로 값축은 그림 영역 높이를 글줄 1.5개로 나눈 칸 수(3~10칸)를 넘지 않는 가장 작은 1·2·5
/// 단위를 쓴다. 칸 수는 그 단위로 실제로 만든 축(시작·끝 포함)으로 센다. 데스크톱 한컴 2020
/// Print 실측(10pt): 그림 높이 137px 에서 5칸(1,5→0~6 2 단위, 3,3→0~4 1 단위), 187px 에서
/// 7칸(3,3→0~3.5 0.5 단위, 9.6,9.95→8.6~10 0.2 단위, 9.5,9.8→8~10 0.5 단위), 283px 에서
/// 10칸(2,4.5→0~5 0.5 단위).
///
/// 가로 값축은 0부터 시작하면 종전 글줄 예산을 쓴다. 0이 아닌 값에서 시작하면 눈금 사이
/// 간격이 가장 넓은 눈금 숫자의 `HORIZONTAL_LABEL_PITCH` 배 이상인 가장 작은 단위를 쓴다.
/// 데스크톱 한컴 2020 Print 에서 2.9,3 은 그림 너비 262px 에서 0.1(0.05 이면 간격/숫자 1.12배),
/// 315px 에서 0.05(1.35배), 4.65~4.95 는 281px 에서 0.1(1.73배)이다.
/// `data_min` 은 0으로 내리기 전의 원 최솟값이다. 값이 몰린 양수 축은
/// [`positive_axis_floor`] 에서 시작하고, 끝은 올린 눈금이 최댓값에 단위의 0.2 이내로
/// 붙을 때만 한 칸 더 둔다(4.65,4.95→4~5, 98,99→85~105).
fn automatic_scale(
    data_min: f64,
    min: f64,
    max: f64,
    length: f64,
    font: f64,
    vertical: bool,
    label_width: &dyn Fn(ValueScale) -> f64,
) -> ValueScale {
    if length.abs() <= f64::EPSILON {
        return ValueScale::from_tuple((0.0, 0.0, 1.0));
    }
    // Hancom 2020 Print의 밀집된 큰 양수 세로축은 범위의 10%를
    // 최솟값 아래에 확보하고 그 단위로 내린다. 2520..2900 및
    // 252..290은 각각 2400..3000, 240..300이다. 이 경우 기존의
    // 3.3칸 강제 확장은 실제 축보다 한 칸을 더 만들 수 있다.
    let clustered_large_vertical = vertical
        && data_min > 0.0
        && max >= 100.0
        && max > data_min
        && (max - data_min) / max < 1.0 / 6.0;
    let floor = if clustered_large_vertical {
        Some(data_min - (max - data_min) * 0.1)
    } else {
        positive_axis_floor(data_min, max)
    };
    let min = floor.unwrap_or(min.min(0.0));
    let max = max.max(0.0);
    let span = (max - min).max(f64::EPSILON);
    let line_height = axis_line_height(font);
    if vertical {
        let limit = (length.abs() / (line_height * 1.5))
            .floor()
            .clamp(3.0, 10.0);
        return nice_steps(span)
            .map(|step| {
                let minimum_steps = if clustered_large_vertical {
                    0.0
                } else {
                    FLOOR_MIN_STEPS_BELOW_MAX
                };
                scale_with_floor_steps(floor, min, max, span, step, minimum_steps)
            })
            .find(|scale| (scale.max - scale.min) / scale.step <= limit + 1e-9)
            .unwrap_or_else(|| ValueScale::from_tuple((min, max, span)));
    }
    if floor.is_some() {
        return nice_steps(span)
            .map(|step| scale_with_step(floor, min, max, span, step))
            .find(|scale| fits_horizontal_ticks(*scale, length, label_width))
            .unwrap_or_else(|| ValueScale::from_tuple((min, max, span)));
    }
    let budget = (1.0 + (length.abs() / (line_height * 2.0)).round()).clamp(3.0, 10.0);
    if min < 0.0 {
        return nice_steps(span)
            .map(|step| scale_with_step(None, min, max, span, step))
            .find(|scale| (scale.max - scale.min) / scale.step <= budget + 1e-9)
            .unwrap_or_else(|| ValueScale::from_tuple((min, max, span)));
    }
    let raw_step = span / budget;
    let magnitude = 10.0_f64.powf(raw_step.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|n| n * magnitude)
        .find(|n| *n > raw_step * (1.0 + 1e-9))
        .unwrap_or(magnitude * 20.0);
    scale_with_step(None, min, max, span, step)
}

/// 가로 값축의 숫자 너비에 따라 눈금 간격을 고른다. 범위가 저장된 축은
/// 마지막 눈금 뒤에 한 칸보다 작은 공간도 남을 수 있으므로 칸 수를 반올림하지 않는다.
fn fits_horizontal_ticks(
    scale: ValueScale,
    length: f64,
    label_width: &dyn Fn(ValueScale) -> f64,
) -> bool {
    const HORIZONTAL_LABEL_PITCH: f64 = 1.25;
    let count = (scale.max - scale.min) / scale.step;
    count <= 10.0 + 1e-9 && length.abs() / count >= label_width(scale) * HORIZONTAL_LABEL_PITCH
}

/// 3D 세로 축은 최대 다섯 칸을 두고 큰 글줄에는 더 성긴 단위를 고른다.
/// 묶은 막대의 원래 최댓값이 눈금에 닿으면 그 범위를 유지하되 두 칸은 확보한다.
fn automatic_3d_vertical(min: f64, max: f64, height: f64, font: f64) -> ValueScale {
    let min = min.min(0.0);
    let max = max.max(0.0);
    if max <= min {
        return ValueScale::from_tuple((min, max, 1.0));
    }
    let line_height = font * crate::legend_layout::TEXT_LINE_EM;
    let budget = (1.0 + (height.abs() / (line_height * 2.0)).round()).clamp(2.0, 5.0);
    let raw_step = (max - min) / budget;
    let magnitude = 10.0_f64.powf(raw_step.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|n| n * magnitude)
        .find(|step| *step >= raw_step * (1.0 - 1e-9))
        .unwrap_or(magnitude * 10.0);
    let mut scaled_min = (min / step).floor() * step;
    let mut scaled_max = (max / step).ceil() * step;
    // 큰 글자의 두 칸 예산에서도 단위 선택 후 한 칸만 남길 수 있다.
    // 한컴의 자동 축은 같은 단위를 유지하며 데이터 바깥으로 두 칸을 확보한다.
    if scaled_max - scaled_min < step * 2.0 {
        if max > 0.0 {
            scaled_max = scaled_min + step * 2.0;
        } else {
            scaled_min = scaled_max - step * 2.0;
        }
    }
    ValueScale {
        min: scaled_min,
        max: scaled_max,
        step,
    }
}

/// 범위의 양 끝을 유지하며 기존 눈금의 부분집합으로 글줄 겹침을 피한다.
fn fit_3d_vertical_ticks(scale: &mut ValueScale, height: f64, font: f64) -> bool {
    let span = scale.max - scale.min;
    if span <= 0.0 || scale.step <= 0.0 {
        return false;
    }
    let count = span / scale.step;
    let intervals = count.round();
    if (count - intervals).abs() > 1e-7 || !(2.0..=2000.0).contains(&intervals) {
        return false;
    }
    let intervals = intervals as usize;
    let capacity = (height / (font * crate::legend_layout::TEXT_LINE_EM))
        .floor()
        .max(1.0) as usize;
    if intervals <= capacity {
        return false;
    }
    let factor = (2..=intervals)
        .find(|factor| intervals.is_multiple_of(*factor) && intervals / factor <= capacity)
        .unwrap_or(intervals);
    scale.step *= factor as f64;
    true
}

#[derive(Clone, Copy)]
pub(super) struct ChartScales {
    pub primary: ValueScale,
    pub secondary: ValueScale,
}

impl ChartScales {
    pub fn new(
        chart: &OoxmlChart,
        width: f64,
        height: f64,
        measure: &dyn Fn(&str, f64, &str) -> f64,
    ) -> Self {
        // 눈금 칸 수는 값축 숫자가 차지하는 글줄로 정한다. 값축이 글자 크기를 따로 저장하면 그 크기다
        // (문서 #771 40쪽: 그림 높이 206px, 값축 9pt 에서 0~160 을 20 단위 8칸으로 그린다).
        let font = axis_label_font_px(
            chart,
            &axis_at(
                chart,
                if chart.chart_type == OoxmlChartType::Bar {
                    AxisPos::Bottom
                } else {
                    AxisPos::Left
                },
            ),
        );
        let label_width = |scale: ValueScale| scale.label_width(chart, 0, measure);
        let (min, max) = raw_value_bounds(chart.series.iter());
        if chart.chart_type == OoxmlChartType::Scatter {
            return Self {
                primary: ValueScale::from_tuple(scatter_range(chart.series.iter().flat_map(|s| {
                    s.values
                        .iter()
                        .enumerate()
                        .filter(|(index, _)| s.missing_values.binary_search(index).is_err())
                        .map(|(_, value)| *value)
                }))),
                secondary: ValueScale::from_tuple(scatter_range(chart.series.iter().flat_map(
                    |s| {
                        s.x_values
                            .iter()
                            .enumerate()
                            .filter(|(index, _)| s.missing_x_values.binary_search(index).is_err())
                            .map(|(_, value)| *value)
                    },
                ))),
            };
        }
        let data_min = raw_data_min(chart.series.iter());
        let mut primary = automatic_scale(data_min, min, max, height, font, true, &label_width);
        let secondary = if chart.is_combo() || chart.has_secondary_axis {
            let pri: Vec<_> = chart.series.iter().filter(|s| s.axis_group == 0).collect();
            let sec: Vec<_> = chart.series.iter().filter(|s| s.axis_group == 1).collect();
            if !pri.is_empty() {
                let data_min = raw_data_min(pri.iter().copied());
                let (min, max) = raw_value_bounds(pri.into_iter());
                primary = automatic_scale(data_min, min, max, height, font, true, &label_width);
            }
            if sec.is_empty() {
                ValueScale::from_tuple((0.0, 1.0, 0.2))
            } else {
                let data_min = raw_data_min(sec.iter().copied());
                let (min, max) = raw_value_bounds(sec.into_iter());
                automatic_scale(data_min, min, max, height, font, true, &label_width)
            }
        } else {
            let bars = matches!(
                chart.chart_type,
                OoxmlChartType::Column | OoxmlChartType::Bar
            );
            let grouping = if chart.chart_type == OoxmlChartType::Line {
                chart.line_grouping
            } else {
                chart.grouping
            };
            let horizontal = chart.chart_type == OoxmlChartType::Bar;
            let ticks = if horizontal {
                HORIZONTAL_AXIS_TICKS
            } else {
                VERTICAL_AXIS_TICKS
            };
            let length = if horizontal { width } else { height };
            if grouping == BarGrouping::PercentStacked {
                // 가로 값축의 숫자가 10% 간격에 들어가면 한컴도 10% 단위로 쓴다(문서 이슈 #800 11쪽).
                let fine = ValueScale::from_tuple((0.0, 100.0, 10.0));
                primary = if horizontal
                    && bars
                    && !chart.is_3d
                    && fits_horizontal_ticks(fine, width, &label_width)
                {
                    fine
                } else {
                    ValueScale::from_tuple((0.0, 100.0, 20.0))
                };
            } else if grouping == BarGrouping::Stacked {
                let count = chart
                    .series
                    .iter()
                    .map(|s| s.values.len())
                    .max()
                    .unwrap_or(0);
                let positive = (0..count)
                    .map(|ci| category_positive_sum(chart, ci))
                    .fold(0.0, f64::max);
                let negative = (0..count)
                    .map(|ci| {
                        chart
                            .series
                            .iter()
                            .map(|s| s.values.get(ci).copied().unwrap_or(0.0).min(0.0))
                            .sum::<f64>()
                    })
                    .fold(0.0, f64::min);
                primary = if chart.is_3d && bars {
                    let (min, max, step) = nice_axis(0.0, positive.max(1.0), ticks);
                    ValueScale::from_tuple((min, max + if horizontal { 0.0 } else { step }, step))
                } else {
                    automatic_scale(
                        0.0,
                        negative,
                        positive.max(f64::EPSILON),
                        length,
                        font,
                        !horizontal,
                        &label_width,
                    )
                };
            } else if chart.is_3d && bars {
                primary = if horizontal {
                    ValueScale::from_tuple(nice_axis_no_headroom(min, max, HORIZONTAL_AXIS_TICKS))
                } else {
                    automatic_3d_vertical(min, max, height, font)
                };
            } else if chart.chart_type == OoxmlChartType::Stock {
                let (min, max, step) = nice_axis_no_headroom(min, max, VERTICAL_AXIS_TICKS);
                primary = ValueScale::from_tuple((min, max + step, step));
            } else if horizontal {
                primary = automatic_scale(data_min, min, max, length, font, false, &label_width);
            }
            // 저장 범위는 측정 뒤 paint에서 덮어쓰지 않고 이 결과에서 확정한다.
            if bars || chart.chart_type == OoxmlChartType::Line {
                let axis = axis_at(
                    chart,
                    if horizontal {
                        AxisPos::Bottom
                    } else {
                        AxisPos::Left
                    },
                );
                if let Some(min) = axis.minimum {
                    primary.min = min;
                }
                if let Some(max) = axis.maximum.filter(|max| *max > primary.min) {
                    primary.max = max;
                }
                let percent = axis.format_code.as_deref().is_some_and(|s| s.contains('%'));
                let explicit_numeric_scale =
                    !chart.is_3d && !percent && grouping != BarGrouping::PercentStacked;
                let span = primary.max - primary.min;
                if let Some(step) = axis.major_unit.filter(|step| {
                    // 범위보다 지나치게 작은 단위는 측정 가능한 눈금 수를 넘어선다.
                    explicit_numeric_scale
                        && step.is_finite()
                        && *step > 0.0
                        && span / step <= MAX_TICK_INTERVALS
                }) {
                    primary.step = step;
                    if axis.minimum.is_none() {
                        primary.min = (primary.min / step + 1e-9).floor() * step;
                    }
                    if axis.maximum.is_none() {
                        primary.max = (primary.max / step - 1e-9).ceil() * step;
                    }
                } else if axis.minimum.is_some() || axis.maximum.is_some() {
                    primary.step = if chart.is_3d && !horizontal {
                        automatic_3d_vertical(primary.min, primary.max, height, font).step
                    } else if horizontal && explicit_numeric_scale && span > 0.0 {
                        // 양 끝은 저장 범위를 그대로 쓰고, 단위만 자동 축과 같은 글자 폭으로 고른다.
                        nice_steps(span)
                            .take_while(|step| *step <= span)
                            .find(|&step| {
                                fits_horizontal_ticks(
                                    ValueScale { step, ..primary },
                                    width,
                                    &label_width,
                                )
                            })
                            .unwrap_or(span)
                    } else if explicit_numeric_scale && span > 0.0 {
                        let limit = (height.abs() / (axis_line_height(font) * 1.5))
                            .floor()
                            .clamp(3.0, 10.0);
                        nice_steps(span)
                            .take_while(|step| *step <= span)
                            .find(|step| span / step <= limit + 1e-9)
                            .unwrap_or(span)
                    } else {
                        span / if percent { 5.0 } else { ticks }
                    };
                }
            }
            ValueScale::from_tuple((0.0, 1.0, 0.2))
        };
        Self { primary, secondary }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct CategoryLabelLayout {
    pub rotation_degrees: f64,
    pub maximum_advance: f64,
    pub axis_fraction: f64,
    pub axis_drawn_by_grid: bool,
    pub label_stride: usize,
    pub label_font: f64,
    pub east_asian_vertical: bool,
}

impl CategoryLabelLayout {
    pub fn new(chart: &OoxmlChart, width: f64, measure: &dyn Fn(&str, f64, &str) -> f64) -> Self {
        let category_axis = chart.axes.iter().find(|axis| {
            axis.kind == AxisKind::Category
                && !chart.is_3d
                && !chart.is_combo()
                && !chart.has_secondary_axis
                && axis.pos
                    == if chart.chart_type == OoxmlChartType::Bar {
                        AxisPos::Left
                    } else {
                        AxisPos::Bottom
                    }
        });
        let font = category_axis
            .and_then(|axis| axis.label_size_pt)
            .map(|pt| pt * PX_PER_PT)
            .unwrap_or_else(|| label_font_px(chart));
        let family = chart.text_font_family.as_deref().unwrap_or("sans-serif");
        let maximum_advance = chart
            .categories
            .iter()
            .map(|s| measure(s, font, family))
            .fold(0.0, f64::max);
        let count = chart.categories.len().max(
            chart
                .series
                .iter()
                .map(|s| s.values.len())
                .max()
                .unwrap_or(0),
        );
        let needs_rotation = matches!(
            chart.chart_type,
            OoxmlChartType::Column | OoxmlChartType::Line | OoxmlChartType::Stock
        ) && count > 0
            && maximum_advance + TICK_GAP * 2.0 > width / count as f64;
        let rotation_degrees = if !needs_rotation {
            0.0
        } else if (maximum_advance + font) * std::f64::consts::FRAC_1_SQRT_2 <= width / count as f64
        {
            45.0
        } else {
            90.0
        };
        Self {
            rotation_degrees,
            maximum_advance,
            axis_fraction: 0.0,
            axis_drawn_by_grid: false,
            label_stride: 1,
            label_font: font,
            east_asian_vertical: category_axis.is_some_and(|axis| axis.east_asian_vertical),
        }
    }

    fn left_reservation(self) -> f64 {
        if self.east_asian_vertical {
            self.label_font
        } else {
            self.maximum_advance
        }
    }

    /// 최종 축에 글줄이 겹치지 않는 간격으로 표시한다. 범주·막대·눈금의 소속은 유지한다.
    fn fit_labels(&mut self, chart: &OoxmlChart, width: f64, height: f64, horizontal: bool) {
        let (extent, length) = if horizontal && !chart.is_3d {
            // 가로 막대의 범주 축은 세로다. eaVert는 한 글줄 전체가 축과 나란하다.
            let extent = if self.east_asian_vertical {
                self.maximum_advance
            } else {
                axis_line_height(self.label_font)
            };
            (extent, height)
        } else if self.rotation_degrees == 90.0 {
            (self.label_font, width)
        } else {
            return;
        };
        let count = chart.categories.len().max(
            chart
                .series
                .iter()
                .map(|series| series.values.len())
                .max()
                .unwrap_or(0),
        );
        if count == 0 {
            return;
        }
        let pitch = length / count as f64;
        self.label_stride = if pitch > 0.0 {
            (extent / pitch).ceil().clamp(1.0, count as f64) as usize
        } else {
            count
        };
    }

    pub fn bottom_reservation(self, crosses_inside: bool) -> f64 {
        let font = self.label_font;
        if crosses_inside {
            FRAME_PAD + font * 0.5
        } else if self.rotation_degrees > 0.0 {
            let radians = self.rotation_degrees.to_radians();
            FRAME_PAD + font + self.maximum_advance * radians.sin() + font * radians.cos()
        } else {
            FRAME_PAD + category_text_bottom(font)
        }
    }

    pub fn axis_y(self, y: f64, height: f64) -> f64 {
        y + height * (1.0 - self.axis_fraction)
    }
}

/// 반복 계산에서 예약한 여백과 최종 축·그리기 프레임을 함께 반환한다.
pub(super) struct CartesianLayout {
    /// 저장된 그림 영역 상자를 쓰는 차트의 위쪽 좌표. 자동 배치는 `None` 이다.
    pub stored_top: Option<f64>,
    /// 레이블 이동 거리의 기준이 되는 차트 상자 크기.
    pub frame: [f64; 2],
    pub left: f64,
    pub width: f64,
    pub height: f64,
    pub scales: ChartScales,
    pub category: CategoryLabelLayout,
    pub scene: Option<super::chart_3d::SceneFrame>,
}

impl CartesianLayout {
    pub fn new(
        chart: &OoxmlChart,
        width: f64,
        height: f64,
        title_height: f64,
        legend_height: f64,
        legend_width: f64,
        has_title: bool,
        has_side_legend: bool,
        measure: &dyn Fn(&str, f64, &str) -> f64,
    ) -> Self {
        let font = label_font_px(chart);
        let horizontal = chart.chart_type == OoxmlChartType::Bar
            && !chart.is_combo()
            && !chart.has_secondary_axis;
        let pie = chart.chart_type == OoxmlChartType::Pie;
        let raw_min = raw_value_bounds(chart.series.iter()).0;
        let crosses_inside = !horizontal
            && !chart.is_3d
            && axis_at(chart, AxisPos::Left).minimum.unwrap_or(raw_min) < 0.0;
        let mut left: f64 = 0.0;
        let mut right: f64 = 0.0;
        let mut rotation_degrees: f64 = 0.0;
        loop {
            let plot_width = (width - left - right - legend_width).max(0.0);
            let mut category = CategoryLabelLayout::new(chart, plot_width, measure);
            if category.rotation_degrees > rotation_degrees {
                // 방향이 바뀌면 이전 방향의 숫자 라벨 예약은 다시 계산한다.
                // 이 이후의 너비 감소로 이미 세운 글줄을 수평으로 되돌리지는 않는다.
                rotation_degrees = category.rotation_degrees;
                left = 0.0;
                right = 0.0;
                continue;
            }
            category.rotation_degrees = rotation_degrees;
            let bottom = if pie {
                font * hancom_default::PIE_BOTTOM_PAD_EM
            } else {
                let reservation = category.bottom_reservation(crosses_inside);
                if horizontal && chart.implicit_style {
                    reservation - FRAME_PAD
                        + axis_label_font_px(chart, &axis_at(chart, AxisPos::Bottom))
                } else if horizontal && !chart.is_3d && !has_title {
                    // 같은 Print에서 하단 수치 라벨 예약은 1/8 기본 여백만 작다.
                    reservation - FRAME_PAD / 8.0
                } else {
                    reservation
                }
            };
            let remaining_height = height - title_height - legend_height - bottom;
            let plot_height = if pie || chart.is_3d {
                remaining_height.max(0.0)
            } else {
                remaining_height
            };
            let mut scales = ChartScales::new(chart, plot_width, plot_height, measure);
            if crosses_inside || (horizontal && !chart.is_3d) {
                category.axis_fraction = scales.primary.zero_fraction();
            }
            if !chart.is_3d && !chart.is_combo() && !chart.has_secondary_axis {
                let (cat_pos, value_pos) = if horizontal {
                    (AxisPos::Left, AxisPos::Bottom)
                } else {
                    (AxisPos::Bottom, AxisPos::Left)
                };
                let cat_axis = axis_at(chart, cat_pos);
                let value_axis = axis_at(chart, value_pos);
                let scale = scales.primary;
                let crossing = scale.min + category.axis_fraction * (scale.max - scale.min);
                let tick = (crossing - scale.min) / scale.step;
                category.axis_drawn_by_grid = value_axis.major_gridlines
                    && matches!(cat_axis.line, LineSpec::Solid { .. })
                    && cat_axis.line == value_axis.grid_line
                    && tick.is_finite()
                    && (tick - tick.round()).abs() < 1e-7;
            }

            let tickless = horizontal && !chart.is_3d && bar_axes_are_tickless(chart);
            let needed_left = if pie {
                0.0
            } else if horizontal {
                if !chart.is_3d && scales.primary.min < 0.0 {
                    // Category labels are on the interior zero axis. Reserve only
                    // what extends left of the plot; value tick labels still need space.
                    let numeric = scales.primary.label_width(chart, 0, measure) * 0.5
                        + if chart.implicit_style {
                            FRAME_PAD * 0.85
                        } else {
                            axis_label_font_px(chart, &axis_at(chart, AxisPos::Bottom))
                        };
                    let categories = (category.left_reservation() + FRAME_PAD
                        - plot_width * category.axis_fraction)
                        .max(0.0);
                    numeric.max(categories)
                } else {
                    // 눈금 표시를 끈 범주 축은 눈금 길이만큼 라벨이 축에 붙는다.
                    category.left_reservation() + FRAME_PAD * 2.05
                        - if tickless {
                            category.label_font * hancom_default::TICK_EM
                        } else {
                            0.0
                        }
                }
            } else {
                scales.primary.label_width(chart, 0, measure) + FRAME_PAD * 1.8
            };
            let needed_right = if chart.has_secondary_axis {
                scales.secondary.label_width(chart, 1, measure) + FRAME_PAD * 1.8
            } else if horizontal {
                // 마지막 수치 라벨은 축 끝을 중심으로 놓인다.
                // 중간의 소수 눈금이 정수 끝점보다 넓어도 같은 숫자열로 예약한다.
                scales.primary.label_width(chart, 0, measure) * 0.5
                    + if (scales.primary.min < 0.0 && !chart.is_3d) || tickless {
                        if chart.implicit_style {
                            FRAME_PAD * 0.85
                        } else {
                            axis_label_font_px(chart, &axis_at(chart, AxisPos::Bottom))
                        }
                    } else {
                        FRAME_PAD * 1.3
                    }
            } else if chart.chart_type == OoxmlChartType::Scatter {
                let family = chart.text_font_family.as_deref().unwrap_or("sans-serif");
                measure(&format_num(scales.secondary.max, None), font, family) * 0.5
                    + FRAME_PAD * 1.3
            } else if pie {
                font * hancom_default::PIE_RIGHT_PAD_EM
            } else if has_side_legend {
                FRAME_PAD
            } else {
                // 옆 범례와의 분리 여백은 범례가 있을 때만 필요하다.
                // 하단 범례·범례 없음은 기본 바깥 여백을 소비한다.
                FRAME_PAD * 0.6
            };
            // 같은 숫자 예산과 라벨 방향에는 같은 글자들이 생긴다. 필요한 여백만
            // 단조롭게 예약하여 축 간격 변경이 앞선 측정 결과를 무효화하지 않게 한다.
            if needed_left <= left + 1e-7 && needed_right <= right + 1e-7 {
                let scene = loop {
                    let scene = super::chart_3d::SceneFrame::new(
                        chart,
                        [width, height],
                        [plot_width, plot_height],
                        [title_height, legend_height, legend_width],
                        has_title,
                        category,
                        scales,
                        measure,
                    );
                    if let Some(frame) = &scene {
                        let [projected_width, projected_height] = frame.projected_size(chart);
                        if category.rotation_degrees == 0.0 && !horizontal {
                            let projected =
                                CategoryLabelLayout::new(chart, projected_width, measure);
                            if projected.rotation_degrees > 0.0 {
                                rotation_degrees = projected.rotation_degrees;
                                break None;
                            }
                        }
                        if !horizontal
                            && fit_3d_vertical_ticks(&mut scales.primary, projected_height, font)
                        {
                            continue;
                        }
                    }
                    break scene;
                };
                if category.rotation_degrees < rotation_degrees {
                    left = 0.0;
                    right = 0.0;
                    continue;
                }
                if let Some(frame) = &scene {
                    let [width, height] = frame.projected_size(chart);
                    category.fit_labels(chart, width, height, horizontal);
                } else if !chart.is_3d {
                    category.fit_labels(chart, plot_width, plot_height, horizontal);
                }
                if let Some(layout) = chart
                    .plot_layout
                    .filter(|_| !chart.is_3d && !pie && !horizontal && !chart.is_combo())
                    .filter(|_| !chart.has_secondary_axis)
                {
                    return Self::stored(chart, layout, width, height, crosses_inside, measure);
                }
                return Self {
                    stored_top: None,
                    frame: [width, height],
                    left,
                    width: plot_width,
                    height: plot_height,
                    scales,
                    category,
                    scene,
                };
            }
            left = left.max(needed_left);
            right = right.max(needed_right);
        }
    }

    /// 저장된 그림 영역 상자. 비율 그대로 놓되 축 글자가 차트 상자 밖으로 나가지 않는 만큼만 밀고
    /// 줄인다. 크기는 먼저 자리를 민 뒤 남은 공간까지 유지한다.
    ///
    /// 한컴 2020 Print(문서 #77 3쪽과 상자 비율만 바꾼 꺾은선 합성 문서, 429.8×249.7px):
    /// x·y·w·h=0.2·0.2·0.5·0.5 는 그 비율 그대로이고, 0·0·1·1 은 10pt 에서 왼쪽 49.2·위 11.4·
    /// 아래 34.5px, 20pt 에서 85.2·19.4·60.1px 를 남기고 오른쪽은 상자 끝까지 간다.
    /// 0.05·0.02·0.8·0.8 은 위로 11.4px 밀린 뒤에도 높이 0.8 을 지킨다.
    fn stored(
        chart: &OoxmlChart,
        layout: crate::PlotLayout,
        width: f64,
        height: f64,
        crosses_inside: bool,
        measure: &dyn Fn(&str, f64, &str) -> f64,
    ) -> Self {
        let value_axis = axis_at(chart, AxisPos::Left);
        let value_font = axis_label_font_px(chart, &value_axis);
        let category_axis = axis_at(chart, AxisPos::Bottom);
        let top_room = if value_axis.deleted {
            0.0
        } else {
            TICK_GAP + value_font * 0.6
        };
        let top = (layout.y * height).max(top_room);
        let mut plot_width = layout.width * width;
        loop {
            let mut category = CategoryLabelLayout::new(chart, plot_width, measure);
            let bottom_room = if category_axis.deleted || crosses_inside {
                top_room
            } else if category.rotation_degrees > 0.0 {
                category.bottom_reservation(false)
            } else {
                FRAME_PAD * 2.0 / 3.0 + category.label_font * 1.92
            };
            let plot_height = (layout.height * height)
                .min(height - top - bottom_room)
                .max(0.0);
            let scales = ChartScales::new(chart, plot_width, plot_height, measure);
            let left_room = if value_axis.deleted {
                0.0
            } else {
                TICK_GAP + scales.primary.label_width(chart, 0, measure) + FRAME_PAD
            };
            let left = (layout.x * width).max(left_room);
            let fitted = (layout.width * width).min(width - left).max(0.0);
            // 폭은 줄어들기만 하므로 범주 글자의 방향은 많아야 두 번 바뀐다.
            if fitted < plot_width - 1e-7 {
                plot_width = fitted;
                continue;
            }
            if crosses_inside {
                category.axis_fraction = scales.primary.zero_fraction();
            }
            category.fit_labels(chart, plot_width, plot_height, false);
            return Self {
                stored_top: Some(top),
                frame: [width, height],
                left,
                width: plot_width,
                height: plot_height,
                scales,
                category,
                scene: None,
            };
        }
    }
}
