//! 고정형 회귀. HWP 번호 모양 코드 여섯 가지를 공개 NumberFormat 변환 결과와 대조한다.
//! 주석 갱신 2026-12-22T10:23:59+09:00. src/renderer/layout/tests.rs의 직전 변경은
//! a7c5e280b5ee2b39eddd06d05e5f277b3446a270 (2026-12-17T03:18:53+09:00)이다.
//! 공개 API의 코드값만 확인하며 문서를 조판하거나 인쇄하지 않아 시각 측정은 해당하지 않는다.

use rhwp::renderer::NumberFormat as NumFmt;

#[test]
fn test_numbering_format_to_number_format() {
    assert_eq!(NumFmt::from_hwp_format(10), NumFmt::HangulJamo);
    assert!(matches!(NumFmt::from_hwp_format(0), NumFmt::Digit));
    assert!(matches!(NumFmt::from_hwp_format(1), NumFmt::CircledDigit));
    assert!(matches!(NumFmt::from_hwp_format(2), NumFmt::RomanUpper));
    assert!(matches!(NumFmt::from_hwp_format(8), NumFmt::HangulGaNaDa));
    assert!(matches!(NumFmt::from_hwp_format(255), NumFmt::Digit));
}
