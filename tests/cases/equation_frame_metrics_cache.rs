//! 단순 수식 프레임 질의가 같은 수식을 다시 파싱·배치하지 않는지 작업량으로 확인한다.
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
