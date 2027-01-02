//! 표준 EMF+의 지원 가능한 벡터 스트림만 완전하게 재생한다.
//! 일부 레코드를 버려 만든 출력을 성공으로 반환하지 않는다.

mod bitmap;
mod compound_pen;
mod objects;
mod player;
mod stream;

/// 한/글 2020 Print는 EMF 헤더의 Frame을 기준 장치 픽셀로 바꿔 올림한 크기를 그림 상자에
/// 맞춘다. 바깥 WMF 창은 같은 크기를 버림한 정수라 그대로 쓰면 그림이 최대 한 픽셀만큼
/// 커진다. EMF+ 안의 그림이 원본 영역을 적을 때 쓰는 GetBounds(Frame에 1을 더한 크기)와는
/// 다른 규칙이며, #11287 견본 14·27쪽의 인쇄 좌표가 올림과 맞고 1을 더한 크기와는 어긋난다.
/// 두 크기가 한 픽셀 넘게 다르면 같은 그림의 크기로 보지 않고 창을 유지한다.
fn device_frame(bytes: &[u8], window: (f64, f64)) -> (f64, f64) {
    let number = |at| stream::u32_at(bytes, at).map(|value| f64::from(value as i32));
    let extent = |low, high, device, millimeters, window: f64| {
        let frame = (number(high)? - number(low)?) / 100.0;
        let pixels = (frame * number(device)? / number(millimeters)?).ceil();
        (pixels.is_finite() && (pixels - window).abs() <= 1.0).then_some(pixels)
    };
    (
        extent(24, 32, 72, 80, window.0).unwrap_or(window.0),
        extent(28, 36, 76, 84, window.1).unwrap_or(window.1),
    )
}

pub(crate) fn convert_supported(bytes: &[u8], viewport: (f64, f64)) -> Option<Vec<u8>> {
    let mut budget = player::Budget::default();
    let (width, height) = device_frame(bytes, viewport);
    player::render(bytes, (0.0, 0.0, width, height), 0, &mut budget).map(String::into_bytes)
}
