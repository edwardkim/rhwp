//! 고정형: 저장 줄이 일부만 있는 동일 구역의 낡은 경계로 짧은 쪽을 만들지 않는다.
use std::path::Path;

#[test]
fn mixed_line_segments_follow_the_reconstructed_pagination() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue7857");
    for name in [
        "repro_mixed_lineseg.hwpx",
        "repacked-base.hwpx",
        "variant_a_no_lineseg.hwpx",
        "variant_b_p10_no_lineseg.hwpx",
        "variant_c_without_p0_3.hwpx",
        "hancom-origin-mixed-lines.hwpx",
    ] {
        let bytes = std::fs::read(root.join(name)).unwrap();
        let document = rhwp::DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(document.page_count(), 5, "{name}");
    }
}
