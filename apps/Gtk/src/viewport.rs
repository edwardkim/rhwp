use crate::native::PageSize;
use serde::{Deserialize, Serialize};

pub const MARGIN: f64 = 16.0;
pub const MAX_FRAME_DIMENSION: i32 = 2048;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Viewport {
    pub region: Rect,
    pub scale: f64,
    pub zoom: f64,
}

impl Viewport {
    pub fn visible(page: PageSize, window: Rect, zoom: f64, device_scale: f64) -> Option<Self> {
        let page_x = page_left(window.width, page.width * zoom);
        let left = ((window.x - page_x) / zoom).max(0.0);
        let top = ((window.y - MARGIN) / zoom).max(0.0);
        let right = ((window.x + window.width - page_x) / zoom).min(page.width);
        let bottom = ((window.y + window.height - MARGIN) / zoom).min(page.height);
        let region = Rect {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        };
        if region.width <= 0.0
            || region.height <= 0.0
            || window.width <= 0.0
            || window.height <= 0.0
        {
            return None;
        }
        // Skia rounds the edges outwards. Reserve one pixel at either edge.
        let scale = (zoom * device_scale)
            .min(f64::from(MAX_FRAME_DIMENSION - 2) / region.width.max(region.height));
        Some(Self {
            region,
            scale,
            zoom,
        })
    }

    #[cfg(test)]
    fn pixel_bounds(self) -> (i32, i32, i32, i32) {
        let region = self.region;
        (
            (region.x * self.scale).floor() as i32,
            (region.y * self.scale).floor() as i32,
            ((region.x + region.width) * self.scale).ceil() as i32,
            ((region.y + region.height) * self.scale).ceil() as i32,
        )
    }

    pub fn matches_pixels(self, left: i32, top: i32, width: i32, height: i32) -> bool {
        let region = self.region;
        let scale = self.scale;
        near_rounded_edge(region.x * scale, i64::from(left), f64::floor)
            && near_rounded_edge(region.y * scale, i64::from(top), f64::floor)
            && near_rounded_edge(
                (region.x + region.width) * scale,
                i64::from(left) + i64::from(width),
                f64::ceil,
            )
            && near_rounded_edge(
                (region.y + region.height) * scale,
                i64::from(top) + i64::from(height),
                f64::ceil,
            )
    }
}

fn near_rounded_edge(value: f64, actual: i64, round: fn(f64) -> f64) -> bool {
    // A JSON parser may round input f64 coordinates near an integer differently.
    // Allow the other edge rounding only when the unrounded coordinate is close.
    let tolerance = value.abs().max(1.0) * f64::EPSILON * 4.0;
    (round(value - tolerance) as i64..=round(value + tolerance) as i64).contains(&actual)
}

pub fn page_left(available_width: f64, page_width: f64) -> f64 {
    ((available_width - page_width) / 2.0).max(MARGIN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centered_page_and_hidpi_scroll_use_page_coordinates() {
        let page = PageSize {
            width: 600.0,
            height: 800.0,
        };
        let first = Viewport::visible(
            page,
            Rect {
                x: 0.0,
                y: 116.0,
                width: 960.0,
                height: 500.0,
            },
            1.0,
            2.0,
        )
        .unwrap();
        assert_eq!(page_left(960.0, 600.0), 180.0);
        assert_eq!(first.pixel_bounds(), (0, 200, 1200, 1200));
        let zoomed = Viewport::visible(
            page,
            Rect {
                x: 316.0,
                y: 216.0,
                width: 600.0,
                height: 500.0,
            },
            2.0,
            2.0,
        )
        .unwrap();
        assert_eq!(zoomed.pixel_bounds(), (600, 400, 1800, 1400));
    }

    #[test]
    fn large_viewport_keeps_pixel_budget_including_rounded_edges() {
        let page = PageSize {
            width: 6_000.0,
            height: 8_000.0,
        };
        let view = Viewport::visible(
            page,
            Rect {
                x: 16.25,
                y: 216.5,
                width: 3000.0,
                height: 4600.0,
            },
            1.0,
            2.0,
        )
        .unwrap();
        let (left, top, right, bottom) = view.pixel_bounds();
        assert!(right - left <= MAX_FRAME_DIMENSION);
        assert!(bottom - top <= MAX_FRAME_DIMENSION);
        assert!(view.scale < 2.0);
    }

    #[test]
    fn accepts_adjacent_rounding_only_near_an_integer() {
        assert!(near_rounded_edge(2047.0, 2048, f64::ceil));
        assert!(near_rounded_edge(512.0, 511, f64::floor));
        assert!(!near_rounded_edge(2047.0, 2049, f64::ceil));
        assert!(!near_rounded_edge(2046.99, 2048, f64::ceil));
    }
}
