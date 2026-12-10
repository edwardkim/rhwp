//! 관계형으로 반복 열기와 그리기의 수식 프레임 계산 횟수 및 SVG 일치 여부를 확인한다.
//! 주석 갱신 시각은 2026-12-10T13:29:16+09:00이며 직전 파일 커밋은 2026-12-09T20:29:36+09:00 (a6a1cdbd7d5639be4d7655e4437507017b8e425f)이다.
//! 2026-12-10 측정 raw(96dpi, 색상 경계 보정 전 2px 내용 실루엣)는 eq-01 전 1쪽 Native·fresh WASM 각 100.00%다.
//! 근거는 mydocs/pr/assets/pr10143-equation-frame-cache/README.md에 기록했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters;
use rhwp::DocumentCore;

#[test]
fn equation_frame_metrics_are_computed_once_per_equation() {
    let bytes = include_bytes!("../../samples/eq-01.hwp");
    let first = perf_counters::thread_equation_frame_layouts();
    let core = DocumentCore::from_bytes(bytes).unwrap();
    let opened = perf_counters::thread_equation_frame_layouts();
    assert!(
        opened > first,
        "the sample must query simple equation frames"
    );

    // Reopening, repaginating and painting the same equations reuses the frames.
    let again = DocumentCore::from_bytes(bytes).unwrap();
    for page in 0..again.page_count() {
        again.render_page_svg_native(page).unwrap();
    }
    assert_eq!(perf_counters::thread_equation_frame_layouts(), opened);
    assert_eq!(
        core.render_page_svg_native(0).unwrap(),
        again.render_page_svg_native(0).unwrap()
    );
}
