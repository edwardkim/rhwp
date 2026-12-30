//! 사용자가 구역을 끌어 놓은 구형 꺾은선 차트의 그림 영역·값 레이블·범례 자리.
//!
//! 구역 사각형은 표시 크기에 비례해 옮기고, 그 안의 여백은 twip 그대로 쓴다. 사용자가 옮긴 값
//! 레이블은 저장 캐시에서 기본 자리를 빼 얻은 이동량을 twip 그대로 적용한다.
use super::legacy_line_renderer::LOCATION_CUSTOM;
use super::legacy_presentation::{PointLabel, Presentation, Section, Text};
use super::legacy_text_metrics::{cached_size, measure};

/// 구역의 안쪽 여백.
const INSET_TWIP: f64 = 40.0;
/// 범례의 선과 글자 사이.
const LEGEND_TEXT_GAP_TWIP: f64 = 80.0;
/// 범례 한 행이 글자 뒤에 더 차지하는 폭.
const LEGEND_ROW_PADDING_TWIP: f64 = 50.0;
/// 저장 좌표를 정수 twip 으로 반올림하며 생기는 오차.
const CACHE_ROUNDING_TWIP: f64 = 3.0;

pub(super) struct CustomLegend {
    /// 선의 왼끝과 오른끝.
    pub key: [f64; 2],
    pub text: f64,
    pub first_row: f64,
    pub row_step: f64,
    /// 첫 행과 나머지 행의 글자 가운데가 선보다 올라간 거리. 자동 범례의 글자 칸과 같은 규칙이다.
    pub text_lift: [f64; 2],
}

pub(super) struct CustomLineLayout {
    pub plot: [f64; 4],
    pub legend: Option<CustomLegend>,
    unit: f64,
    label_top: f64,
    cached_plot: [f64; 2],
    cached_slots: f64,
    /// 저장 좌표계의 가로 원점과 그림 영역 가운데의 차이.
    cached_origin: f64,
}

/// 값 레이블 상자의 아래끝과 점 사이의 저장 거리. 글자 크기의 2/3 만큼 바깥여백에 더한다.
fn label_gap(label: &Text) -> f64 {
    f64::from(label.metrics.margin) + label.font.size * 20.0 * 2.0 / 3.0
}

fn center_x(label: &PointLabel) -> f64 {
    let rect = label.text.metrics.rect;
    (f64::from(rect[0]) + f64::from(rect[2])) / 2.0
}

fn settle(value: f64) -> f64 {
    if value.abs() <= CACHE_ROUNDING_TWIP {
        0.0
    } else {
        value
    }
}

impl CustomLineLayout {
    pub fn new(
        p: &Presentation,
        categories: usize,
        [width, height]: [f64; 2],
        dpi: f64,
    ) -> Option<Self> {
        let unit = dpi / 1440.0;
        let scale = [
            width / (p.extent[2] - p.extent[0]),
            height / (p.extent[3] - p.extent[1]),
        ];
        let place = |section: &Section| {
            let [x0, y0, x1, y1] = section.rect;
            [
                (x0 - p.extent[0]) * scale[0],
                (p.extent[3] - y1) * scale[1],
                (x1 - p.extent[0]) * scale[0],
                (p.extent[3] - y0) * scale[1],
            ]
        };
        let inset = INSET_TWIP * unit;
        let category = p.labels[0].as_ref()?;
        let value = p.labels[1].as_ref()?;
        let secondary = p
            .series
            .iter()
            .any(|series| series.secondary)
            .then_some(p.labels[2].as_ref())
            .flatten();
        let value_size = measure(value, &value.font, dpi)?;
        let category_size = measure(category, &category.font, dpi)?;
        let value_gap = -f64::from(value.metrics.paint_rect[2]);
        let category_gap = -f64::from(category.metrics.paint_rect[3]);
        let secondary_width = match secondary {
            Some(label) => {
                let gap = f64::from(label.metrics.paint_rect[0]) * unit;
                measure(label, &label.font, dpi)?.width + gap
            }
            None => 0.0,
        };

        let section = place(&p.plot_section);
        let left = section[0] + inset + value_size.width + value_gap * unit;
        let available = section[2] - inset - secondary_width - left;
        let top = section[1] + inset + value_size.height / 2.0;
        let bottom = section[3] - inset - category_size.height - category_gap * unit;
        // 저장 캐시의 범주 칸과 축 높이가 그림 영역의 가로세로 비를 담는다. 구역 너비가 남아도
        // 이 비율까지만 넓힌다.
        let cached_slot = f64::from(category.metrics.rect[2]) - f64::from(category.metrics.rect[0]);
        let cached_plot = [
            cached_slot * categories as f64,
            (f64::from(value.metrics.rect[1]) + f64::from(value.metrics.rect[3])) / 2.0,
        ];
        if cached_plot.iter().any(|size| *size <= 0.0) {
            return None;
        }
        let plot_width = available.min((bottom - top) * cached_plot[0] / cached_plot[1]);
        let plot = [left, top, left + plot_width, bottom];

        let mut layout = Self {
            plot,
            legend: None,
            unit,
            label_top: section[1] + inset,
            cached_plot,
            cached_slots: categories as f64,
            cached_origin: 0.0,
        };
        layout.cached_origin = layout.origin(p, categories);
        if let (Some(_), Some(section)) = (p.legend_font.as_ref(), p.legend_section.as_ref()) {
            if section.visible {
                if section.location != LOCATION_CUSTOM {
                    return None;
                }
                layout.legend = Some(Self::legend(p, place(section), dpi)?);
            }
        }
        Some(layout)
    }

    fn cached_x(&self, index: f64) -> f64 {
        self.cached_plot[0] * ((index + 0.5) / self.cached_slots - 0.5)
    }

    /// 옮기지 않은 레이블이 가장 많이 가리키는 원점.
    fn origin(&self, p: &Presentation, categories: usize) -> f64 {
        let shifts: Vec<f64> = p
            .series
            .iter()
            .flat_map(|series| series.point_labels.iter().take(categories).enumerate())
            .filter_map(|(index, label)| {
                label
                    .as_ref()
                    .map(|label| center_x(label) - self.cached_x(index as f64))
            })
            .collect();
        let votes = |at: f64| {
            shifts
                .iter()
                .filter(|shift| (**shift - at).abs() <= CACHE_ROUNDING_TWIP)
                .count()
        };
        shifts
            .iter()
            .copied()
            .rev()
            .max_by_key(|shift| votes(*shift))
            .unwrap_or(0.0)
    }

    fn legend(p: &Presentation, rect: [f64; 4], dpi: f64) -> Option<CustomLegend> {
        let unit = dpi / 1440.0;
        let mut key = 0.0f64;
        let mut text = 0.0f64;
        let mut print_height = 0.0f64;
        for series in &p.series {
            let label = series.legend.as_ref()?;
            let [width, height] = cached_size(label)?;
            print_height = print_height.max(measure(label, &label.font, dpi)?.height);
            key = key.max(height * unit);
            text = text.max(width * unit);
        }
        let gap = LEGEND_TEXT_GAP_TWIP * unit;
        let row = key + gap + text + LEGEND_ROW_PADDING_TWIP * unit;
        let start = (rect[0] + rect[2] - row) / 2.0;
        let inset = INSET_TWIP * unit;
        let row_step = (rect[3] - rect[1] - 2.0 * inset) / p.series.len() as f64;
        Some(CustomLegend {
            key: [start, start + key],
            text: start + key + gap,
            first_row: rect[1] + inset + row_step / 2.0,
            row_step,
            text_lift: [key / 4.0, key / 8.0].map(|lift| lift + (key - print_height) / 2.0),
        })
    }

    /// 값 레이블의 가운데. `at` 은 범주 번호와 축 위의 비율이다.
    pub fn label_center(
        &self,
        point: [f64; 2],
        at: [f64; 2],
        label: &PointLabel,
        cache: f64,
    ) -> [f64; 2] {
        let gap = label_gap(&label.text);
        let half = f64::from(label.text.metrics.extent[1]) / 2.0 * cache;
        let dx = settle(center_x(label) - self.cached_x(at[0]) - self.cached_origin);
        let dy = settle(
            f64::from(label.text.metrics.rect[1]) - self.cached_plot[1] * (at[1] - 0.5) - gap,
        );
        let y = point[1] - gap * cache - half - dy * self.unit;
        [point[0] + dx * self.unit, y.max(self.label_top + half)]
    }
}
