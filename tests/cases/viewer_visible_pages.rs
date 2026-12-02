use rhwp::renderer::scheduler::{RenderPriority, RenderScheduler, Viewport};
use rhwp::wasm_api::{HwpDocument, HwpViewer};
use serde_json::Value;

#[test]
fn viewer_tracks_mixed_pages_and_zoom_after_reopen() {
    let mut source = HwpDocument::create_empty();
    source.create_blank_document_native().unwrap();
    source.insert_text_native(0, 0, 0, "First").unwrap();
    source.split_section_native(0, 0, 5).unwrap();
    source.insert_text_native(1, 0, 0, "Second").unwrap();
    let mut spec: Value = serde_json::from_str(&source.get_page_def_native(1).unwrap()).unwrap();
    let width = spec["width"].clone();
    spec["width"] = spec["height"].clone();
    spec["height"] = width;
    source.set_page_def_native(1, &spec.to_string()).unwrap();
    for bytes in [source.export_hwp().unwrap(), source.export_hwpx().unwrap()] {
        let document = HwpDocument::from_bytes(&bytes).unwrap();
        let height = |pg| {
            let content: Value =
                serde_json::from_str(&document.get_page_info_native(pg).unwrap()).unwrap();
            content["height"].as_f64().unwrap()
        };
        let (first, second) = (height(0), height(1));
        assert!(first > second);
        let mut viewer = HwpViewer::new(document);
        let first_page_svg = viewer.render_page_svg(0).unwrap();
        let second_page_svg = viewer.render_page_svg(1).unwrap();
        viewer.update_viewport(0.0, first + 30.0, 800.0, 120.0);
        assert_eq!(viewer.visible_pages(), [1]);
        viewer.update_viewport(0.0, first + 1.0, 800.0, 2.0);
        assert!(viewer.visible_pages().is_empty());
        viewer.update_viewport(0.0, first + 11.0 + second, 800.0, 120.0);
        assert!(viewer.visible_pages().is_empty());
        viewer.set_zoom(2.0);
        viewer.update_viewport(0.0, first + 30.0, 800.0, 120.0);
        assert_eq!(viewer.visible_pages(), [0]);
        viewer.update_viewport(0.0, (first + 30.0) * 2.0, 800.0, 120.0);
        assert_eq!(viewer.visible_pages(), [1]);
        viewer.set_zoom(0.0);
        viewer.update_viewport(0.0, (first + 30.0) * 2.0, 800.0, 120.0);
        assert_eq!(viewer.visible_pages(), [1]);
        assert_eq!(viewer.page_count(), 2);
        assert_eq!(viewer.render_page_svg(0).unwrap(), first_page_svg);
        assert_eq!(viewer.render_page_svg(1).unwrap(), second_page_svg);
    }
}

fn scroll(scheduler: &mut RenderScheduler, page: u32) {
    scheduler.update_viewport(Viewport {
        scroll_y: page as f64 * 110.0 + 1.0,
        ..Viewport::new(800.0, 20.0)
    });
}
#[test]
fn scheduler_starts_with_first_page_until_page_heights_arrive() {
    let mut scheduler = RenderScheduler::new(2);
    scheduler.update_viewport(Viewport::new(800.0, 600.0));
    assert_eq!(scheduler.visible_pages(), [0]);
    assert_eq!(scheduler.pending_count(), 2);
    let task = scheduler.next_task().unwrap();
    assert_eq!(
        (task.page_index, task.priority),
        (0, RenderPriority::Immediate)
    );

    scheduler.set_page_heights(&[100.0, 100.0]);
    scheduler.update_viewport(Viewport {
        scroll_y: 102.0,
        ..Viewport::new(800.0, 4.0)
    });
    assert!(scheduler.visible_pages().is_empty());
    assert_eq!(scheduler.pending_count(), 0);
    scroll(&mut scheduler, 1);
    assert_eq!(scheduler.visible_pages(), [1]);

    scheduler.set_page_heights(&[]);
    scroll(&mut scheduler, 0);
    assert!(scheduler.visible_pages().is_empty());
    assert_eq!(scheduler.pending_count(), 0);

    let mut empty = RenderScheduler::new(0);
    empty.update_viewport(Viewport::new(800.0, 600.0));
    assert!(empty.visible_pages().is_empty());
    assert_eq!(empty.pending_count(), 0);
}

#[test]
fn scroll_keeps_only_nearby_tasks_and_promotes_the_visible_page() {
    let mut scheduler = RenderScheduler::new(1_000);
    scheduler.set_page_heights(&vec![100.0; 1_000]);
    scroll(&mut scheduler, 0);
    for page in 1..1_000 {
        scroll(&mut scheduler, page);
    }
    let next = scheduler.next_task().unwrap();
    assert_eq!(
        (next.page_index, next.priority),
        (999, RenderPriority::Immediate)
    );
    assert_eq!(scheduler.pending_count(), 3);
}
#[test]
fn offscreen_explicit_invalidation_survives_scroll_without_duplicates() {
    let mut scheduler = RenderScheduler::new(1_000);
    scheduler.set_page_heights(&vec![100.0; 1_000]);
    scroll(&mut scheduler, 0);
    while let Some(task) = scheduler.next_task() {
        let id = task.id;
        scheduler.complete_task(id);
    }
    scheduler.invalidate_page(50);
    let stale_task = scheduler.next_task().unwrap();
    assert_eq!(stale_task.page_index, 50);
    let stale_id = stale_task.id;
    for _ in 0..25 {
        scheduler.invalidate_page(50);
    }
    scheduler.invalidate_page(1_000);
    scheduler.complete_task(stale_id);
    scheduler.update_zoom(1.5);
    scroll(&mut scheduler, 999);
    assert_eq!(scheduler.pending_count(), 4);
    for page in [999, 997, 998, 50] {
        let next = scheduler.next_task().unwrap();
        assert_eq!(next.page_index, page);
        let id = next.id;
        scheduler.complete_task(id);
    }
    assert!(scheduler.next_task().is_none());
}
