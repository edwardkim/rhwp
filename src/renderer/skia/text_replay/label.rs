//! 가운데 맞춤 한 줄 라벨을 실제로 그리는 글꼴의 폭과 상하 높이로 배치한다.
use super::{borrowed_clusters, fonts, BoundingBox, SkiaTextReplay, TextStyle};

impl SkiaTextReplay<'_> {
    /// SVG의 `text-anchor="middle"`·`dominant-baseline="central"`과 같은 자리에 그린다.
    /// `center`는 전진 폭의 중앙이자 글꼴 ascent·descent의 중앙이다.
    pub(crate) fn draw_centered_label(&self, text: &str, center: [f64; 2], style: &TextStyle) {
        let run_style = fonts::RunFontStyle::new(style);
        let chain = self.style_candidates(style, run_style.font_style);
        let (size, _) = style.script_draw_metrics(style.effective_font_size(), 0.0);
        let mut width = 0.0;
        let mut positions = vec![width];
        let mut metrics = None;
        for (_, cluster) in borrowed_clusters(text) {
            if let Some(font) = fonts::for_text(self, &chain, cluster, size as f32, &run_style) {
                width += f64::from(font.measure_str(cluster, None).0);
                metrics.get_or_insert_with(|| font.metrics().1);
            }
            positions.extend(cluster.chars().map(|_| width));
        }
        // 그릴 글꼴이 하나도 없으면 놓을 글자도 없다.
        let Some(metrics) = metrics else {
            return;
        };
        let ascent = f64::from(-metrics.ascent);
        let height = ascent + f64::from(metrics.descent);
        let line = BoundingBox::new(
            center[0] - width / 2.0,
            center[1] - height / 2.0,
            width,
            height,
        );
        self.draw_text(
            text,
            None,
            line,
            style,
            ascent,
            0.0,
            false,
            None,
            false,
            false,
            false,
            Some(&positions),
            0,
            false,
            false,
        );
    }
}
