//! 관계형 — 축을 자동 눈금으로 저장한 구형 막대·꺾은선 혼합 차트는 자료에서 계산한 두 축과 계열 종류대로 그린다. 쪽수 검사는 고정형이다.
//! 주석 갱신: 2026-12-02T04:22:32+09:00 (처음 작성)
//!
//! 입력: `samples/legacy_chart_auto_axis/customs_trade_auto_axis_combo_chart.hwp` — 공개 보도자료(인천세관
//! 2013년 3월 수출입 동향, 10k 코퍼스 #2634) 5쪽을 `rhwp extract-pages --from 5 --to 5` 로 발췌. 구형
//! VtChart 혼합 차트(종류 9, 막대 + 보조 축 꺾은선) 둘이 있고 두 축 모두 자동 눈금이다(저장 축 범위 없음).
//! 기준: `pdf/legacy_chart_auto_axis/customs_trade_auto_axis_combo_chart-2020.pdf` — 한/글 2020
//! (11.0.0.9172) Hancom PDF Print(`hancom2020_pdf_driver_one_up`), 1쪽.
//! 수정 전: 축 범위가 없으면 구형 표현 해석을 포기해 두 계열을 단일 축 막대로 그렸다(원본 5쪽 Native 53.82).
//!
//! 측정: 2026-12-02, `scripts/visual_sweep.py --silhouette-only` 의 silhouette_raw_match_percent, 96 DPI,
//! compat 2022. 측정 소스는 `9b9b0d8254` 위의 이 변경(커밋 전 작업 트리).
//! - Native: 1쪽 99.97 (전쪽 최저 99.97). 원본 문서 5쪽도 53.82 → 99.97.
//! - fresh WASM: 1쪽 99.92 (전쪽 최저 99.92).
//! - 눈금값·눈금선·막대·꺾은선·표식·범례·축 제목·틀 그림자를 한/글 Print 와 같은 배율로 확대 판독했다.
//!   남은 차이는 레이블 글꼴(굴림)의 글리프다.
//! - 정식 증거: `mydocs/pr/assets/issue_9479/followup/legacy_chart_auto_axis/{native,wasm}/`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;

const FIXTURE: &str = "samples/legacy_chart_auto_axis/customs_trade_auto_axis_combo_chart.hwp";
const HANCOM_PAGES: u32 = 1;

fn svg() -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    let bytes = std::fs::read(&path).expect("fixture");
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    assert_eq!(core.page_count(), HANCOM_PAGES, "한/글 Print 의 전체 쪽수");
    core.render_page_svg_native(0).expect("1쪽 SVG")
}

/// 차트 조각 하나의 SVG 원문.
fn charts(svg: &str) -> Vec<&str> {
    let marker = "data-ole-chart-presentation=\"legacy-mixed-automatic\"";
    let starts: Vec<usize> = svg.match_indices(marker).map(|(at, _)| at).collect();
    starts
        .iter()
        .enumerate()
        .map(|(index, start)| &svg[*start..starts.get(index + 1).copied().unwrap_or(svg.len())])
        .collect()
}

fn has_text(chart: &str, value: &str) -> bool {
    chart.contains(&format!(">{value}</text>"))
}

#[test]
fn automatic_axis_combo_charts_draw_both_axes_from_the_data() {
    let svg = svg();
    let charts = charts(&svg);
    assert_eq!(charts.len(), 2, "쪽의 혼합 차트 둘");
    // 한/글 Print 의 눈금: 수출 0…2000 / −10…20, 수입 0…7000 / −15…20.
    for (chart, primary_top, secondary_bottom) in
        [(charts[0], "2000", "-10"), (charts[1], "7000", "-15")]
    {
        assert!(has_text(chart, primary_top), "주 축 최댓값 {primary_top}");
        assert!(has_text(chart, "0"), "주 축 0");
        assert!(
            has_text(chart, secondary_bottom),
            "보조 축 최솟값 {secondary_bottom}"
        );
        assert!(has_text(chart, "20"), "보조 축 최댓값 20");
        // 축 제목과 범례는 저장 글 그대로다.
        for label in ["(백만$)", "(%)", "금액", "증감률"] {
            assert!(has_text(chart, label), "{label}");
        }
        // 범주 13개 × 막대 계열 하나, 꺾은선 하나에 표식 13개(+ 범례 표식 1개).
        let bars = chart.matches("fill=\"#4b72e3\"").count();
        let markers = chart.matches("fill=\"#993366\"").count();
        assert_eq!(bars, 13 + 1, "막대 13개와 범례 표식");
        assert_eq!(markers, 13 + 1, "꺾은선 표식 13개와 범례 표식");
        assert_eq!(
            chart.matches("stroke=\"#993366\"").count(),
            2,
            "꺾은선과 범례 선"
        );
    }
}
