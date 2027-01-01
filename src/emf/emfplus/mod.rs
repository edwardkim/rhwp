//! 표준 EMF+의 지원 가능한 벡터 스트림만 완전하게 재생한다.
//! 일부 레코드를 버려 만든 출력을 성공으로 반환하지 않는다.

mod bitmap;
mod objects;
mod player;
mod stream;

pub(crate) fn convert_supported(bytes: &[u8], viewport: (f64, f64)) -> Option<Vec<u8>> {
    let mut budget = player::Budget::default();
    player::render(bytes, (0.0, 0.0, viewport.0, viewport.1), 0, &mut budget)
        .map(String::into_bytes)
}

/// 비트맵 하나로 된 그림을 인쇄 띠로 나눌 때 그림 아래에 남는 줄까지 그린다.
///
/// 인쇄 장치는 비트맵을 같은 줄 수의 띠로 나눠 보낸다. 원본 줄 수가 띠 수로 나누어
/// 떨어지지 않으면 마지막 띠의 남는 줄은 원본의 마지막 줄로 채워져 그림 아래로 나온다.
/// `device`는 그림 전체가 인쇄 장치(600 DPI)에서 차지하는 크기다. 돌려주는 값은 SVG와
/// 늘어난 창 높이이며, 남는 줄이 없거나 다른 그리기가 섞인 그림은 `None`이다.
pub(crate) fn convert_with_band_tail(
    bytes: &[u8],
    viewport: (f64, f64),
    device: (f64, f64),
) -> Option<(Vec<u8>, f64)> {
    let mut budget = player::Budget::default();
    player::render_band_tail(bytes, viewport, device, &mut budget)
        .map(|(svg, height)| (svg.into_bytes(), height))
}
