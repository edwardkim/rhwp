//! 관계형 — #10279 가시 쪽과 좌표를 전체 쪽을 순회한 결과와 대조한다.
//! 주석 갱신 2026-12-13 21:26 KST
//! 합성 뷰의 좌표 연산만 검사하므로 한컴 PDF 시각 측정은 해당하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::native_host::view::{
    NativeView, NativeViewConfig, NativeViewPoint, NativeViewRect, NativeViewSize,
    NativeVisiblePage, MAX_VIEW_PAGES,
};

fn size(width: f64, height: f64) -> NativeViewSize {
    NativeViewSize { width, height }
}

fn view(pages: Vec<NativeViewSize>, viewport: NativeViewSize, page_gap: f64) -> NativeView {
    NativeView::new(NativeViewConfig {
        pages,
        viewport,
        zoom: 1.0,
        device_scale: 1.5,
        page_gap,
    })
    .unwrap()
}

// Reconstruct every page from the public inputs. Keep the old intersection
// order so fractional coordinates can be compared without a tolerance.
fn linear_regions(view: &NativeView) -> Vec<NativeVisiblePage> {
    let config = &view.state().config;
    let scroll = view.state().scroll;
    let zoom = config.zoom;
    let mut next_y = 0.0_f64;
    let mut visible = Vec::new();
    for (page, size) in config.pages.iter().enumerate() {
        let width = size.width * zoom;
        let height = size.height * zoom;
        let x = (view.content_size().width - width) / 2.0;
        let y = next_y;
        next_y = y + height + config.page_gap;
        let left = x.max(scroll.x);
        let top = y.max(scroll.y);
        let right = (x + width).min(scroll.x + config.viewport.width);
        let bottom = (y + height).min(scroll.y + config.viewport.height);
        if right <= left || bottom <= top {
            continue;
        }
        let x0 = ((left - x) / zoom).clamp(0.0, size.width);
        let y0 = ((top - y) / zoom).clamp(0.0, size.height);
        let x1 = ((right - x) / zoom).clamp(0.0, size.width);
        let y1 = ((bottom - y) / zoom).clamp(0.0, size.height);
        if x1 <= x0 || y1 <= y0 {
            continue;
        }
        visible.push(NativeVisiblePage {
            page: page as u32,
            page_rect: NativeViewRect {
                x: x - scroll.x,
                y: y - scroll.y,
                width,
                height,
            },
            viewport_rect: NativeViewRect {
                x: left - scroll.x,
                y: top - scroll.y,
                width: right - left,
                height: bottom - top,
            },
            page_region: NativeViewRect {
                x: x0,
                y: y0,
                width: x1 - x0,
                height: y1 - y0,
            },
            raster_scale: zoom * config.device_scale,
        });
    }
    visible
}

#[test]
fn exact_viewport_edges_exclude_gaps_and_horizontal_margins() {
    let mut view = view(
        vec![size(200.0, 20.0), size(60.0, 25.0), size(180.0, 20.0)],
        size(30.0, 10.0),
        10.0,
    );
    // The first gap exactly fills the viewport at y=20. The middle page
    // spans x=70..130, so x=40 and x=130 touch only its horizontal edges.
    for y in [19.75, 20.0, 20.25, 30.0, 54.75, 55.0, 55.25] {
        for x in [40.0, 40.25, 70.0, 129.75, 130.0] {
            view.set_scroll(NativeViewPoint { x, y }).unwrap();
            assert_eq!(view.visible_regions(), linear_regions(&view), "{x}, {y}");
        }
    }
}

#[test]
fn mixed_sizes_match_full_scan_after_zoom_and_scroll() {
    let viewport = size(91.5, 137.5);
    let empty = view(Vec::new(), viewport, 0.0);
    assert_eq!(empty.visible_regions(), linear_regions(&empty));
    let pages = [size(260.5, 44.0), size(12.0, 31.25), size(229.0, 55.5)].repeat(21);
    for gap in [0.0, 7.25] {
        let mut view = view(pages.clone(), viewport, gap);
        for zoom in [1.0, 1.3, 0.625, 2.75] {
            view.zoom_at(zoom, NativeViewPoint { x: 30.5, y: 69.0 })
                .unwrap();
            assert_eq!(view.visible_regions(), linear_regions(&view));
            let limit = view.scroll_limit();
            for fraction in [0.0, 0.25, 0.5, 0.95, 1.0] {
                view.set_scroll(NativeViewPoint {
                    x: limit.x * fraction,
                    y: limit.y * fraction,
                })
                .unwrap();
                assert_eq!(view.visible_regions(), linear_regions(&view));
            }
        }
    }
}

#[test]
fn last_page_of_maximum_length_view_matches_full_scan() {
    let unit = size(1.0, 1.0);
    let mut view = view(vec![unit; MAX_VIEW_PAGES], unit, 0.0);
    view.set_scroll(view.scroll_limit()).unwrap();
    assert_eq!(view.visible_regions(), linear_regions(&view));
}
