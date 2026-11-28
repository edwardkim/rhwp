//! 하단 범례의 동일한 행 구성 결과를 공간 예약과 표시가 공유한다.

use std::ops::Range;

pub(crate) const TEXT_LINE_EM: f64 = 1.3;

pub(crate) struct LegendLayout {
    pub widths: Vec<f64>,
    pub rows: Vec<Range<usize>>,
    pub width: f64,
    pub row_height: f64,
    pub bottom_padding: f64,
}

impl LegendLayout {
    pub fn new(
        mut widths: Vec<f64>,
        chart_width: f64,
        font_size: f64,
        frame_padding: f64,
        wrapped_row_height: f64,
    ) -> Self {
        let mut width: f64 = widths.iter().sum();
        let mut row_height = font_size * TEXT_LINE_EM;
        let rows = if widths.is_empty() {
            Vec::new()
        } else if width <= chart_width - frame_padding * 1.6 || widths.len() == 1 {
            // 한 줄 범례는 각 항목의 전진 폭을 그대로 소비한다.
            std::iter::once(0..widths.len()).collect()
        } else {
            // 여러 줄 범례는 글꼴로 잰 가장 넓은 항목으로 공통 열을 만든다.
            let column_width = widths.iter().copied().fold(0.0, f64::max);
            let columns = ((chart_width / column_width).floor() as usize).clamp(1, widths.len());
            let gutter = if columns > 1 {
                let count = columns as f64;
                (chart_width / count - column_width) / count
            } else {
                0.0
            };
            // 열 사이 여유는 블록 바깥에 다시 붙이지 않는다.
            width = column_width * columns as f64 + gutter * (columns - 1) as f64;
            widths.fill(column_width + gutter);
            row_height = wrapped_row_height;
            (0..widths.len())
                .step_by(columns)
                .map(|start| start..(start + columns).min(widths.len()))
                .collect()
        };
        Self {
            widths,
            rows,
            width,
            row_height,
            bottom_padding: frame_padding * 0.8,
        }
    }

    pub fn height(&self) -> f64 {
        if self.rows.is_empty() {
            0.0
        } else {
            self.rows.len() as f64 * self.row_height + self.bottom_padding
        }
    }
}
