use crate::native::{Frame, Overlay, Page, PageSize};
use crate::viewport::{DocumentLayout, MARGIN, Viewport, page_left};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;

struct Layer(gdk::Texture, graphene::Rect);

#[derive(Default)]
struct Sheet {
    frame: Option<Layer>,
    band: Option<Layer>,
    attempted: Option<(Page, Viewport)>,
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct PageCanvas {
        pub(super) layout: RefCell<Option<DocumentLayout>>,
        pub(super) zoom: Cell<f64>,
        pub(super) visible: Cell<(u32, u32)>,
        pub(super) sheets: RefCell<BTreeMap<u32, Sheet>>,
        pub(super) failed_sizes: RefCell<BTreeSet<u32>>,
        pub(super) overlay: RefCell<Overlay>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PageCanvas {
        const NAME: &'static str = "RhwpGtkPageCanvas";
        type Type = super::PageCanvas;
        type ParentType = gtk::Widget;
        fn class_init(klass: &mut Self::Class) {
            klass.set_accessible_role(gtk::AccessibleRole::Document);
        }
    }
    impl ObjectImpl for PageCanvas {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for PageCanvas {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let layout = self.layout.borrow();
            let Some(layout) = layout.as_ref() else {
                return;
            };
            let zoom = self.zoom.get();
            let overlay = self.overlay.borrow();
            let sheets = self.sheets.borrow();
            for index in self.obj().visible_pages() {
                if index >= layout.count {
                    break;
                }
                let size = layout.size(index);
                let left = page_left(f64::from(self.obj().width()), size.width * zoom);
                let top = layout.top(index, zoom);
                let rect = |x: f64, y: f64, w: f64, h: f64| {
                    graphene::Rect::new(
                        (left + x * zoom) as f32,
                        (top + y * zoom) as f32,
                        (w * zoom) as f32,
                        (h * zoom) as f32,
                    )
                };
                let paper = rect(0., 0., size.width, size.height);
                snapshot.append_color(&gdk::RGBA::WHITE, &paper);
                snapshot.push_clip(&paper);
                if let Some(sheet) = sheets.get(&index) {
                    for Layer(texture, region) in [&sheet.frame, &sheet.band].into_iter().flatten()
                    {
                        snapshot.append_texture(
                            texture,
                            &rect(
                                region.x().into(),
                                region.y().into(),
                                region.width().into(),
                                region.height().into(),
                            ),
                        );
                    }
                }
                for selection in overlay.rects.iter().filter(|r| r.page == index) {
                    let r = selection.bounds;
                    snapshot.append_color(
                        &gdk::RGBA::new(0.16, 0.46, 0.91, 0.30),
                        &rect(r.x, r.y, r.width, r.height),
                    );
                }
                if let Some(caret) = overlay.caret.filter(|r| r.page == index) {
                    snapshot.append_color(
                        &gdk::RGBA::new(0.06, 0.25, 0.55, 1.),
                        &rect(caret.x, caret.y, 1.5 / zoom, caret.height),
                    );
                }
                snapshot.pop();
            }
        }
    }
}

glib::wrapper! {
    pub struct PageCanvas(ObjectSubclass<imp::PageCanvas>)
        @extends gtk::Widget, @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl PageCanvas {
    pub fn new() -> Self {
        glib::Object::builder().property("focusable", true).build()
    }

    pub fn clear(&self) {
        self.imp().layout.replace(None);
        self.imp().sheets.borrow_mut().clear();
        self.imp().failed_sizes.borrow_mut().clear();
        self.imp().visible.set((0, 0));
        self.imp().overlay.replace(Overlay::default());
        self.set_size_request(0, 0);
        self.queue_draw();
    }

    pub fn set_geometry(&self, page: Page, zoom: f64) {
        let (width, height) = {
            let mut layout = self.imp().layout.borrow_mut();
            if self.imp().zoom.get() == zoom
                && layout.as_ref().is_some_and(|l| {
                    l.count == page.count() && l.measured(page.index) == Some(page.size)
                })
            {
                return;
            }
            let layout = layout.get_or_insert_with(|| DocumentLayout::new(page.count(), page.size));
            layout.count = page.count();
            layout.measure(page.index, page.size);
            layout.extent(zoom)
        };
        self.imp().zoom.set(zoom);
        self.set_size_request(width.ceil() as i32, height.ceil() as i32);
        self.queue_draw();
    }

    pub fn invalidate_layout(&self, page: Page) {
        // Preserve the last painted pixels until replacements of the new revision arrive.
        self.imp().failed_sizes.borrow_mut().clear();
        if let Some(layout) = self.imp().layout.borrow_mut().as_mut() {
            layout.invalidate(page.count());
        }
    }

    pub fn visible_pages(&self) -> RangeInclusive<u32> {
        let (first, last) = self.imp().visible.get();
        first..=last
    }

    pub fn update_visible(&self, y: f64, height: f64, max_y: f64) -> Option<u32> {
        let layout = self.imp().layout.borrow();
        let layout = layout.as_ref()?;
        let z = self.imp().zoom.get();
        let first = layout.page_at(y, z);
        let last = layout.page_at(y + height, z);
        if self.imp().visible.replace((first, last)) != (first, last) {
            self.imp()
                .sheets
                .borrow_mut()
                .retain(|&i, _| i >= first.saturating_sub(1) && i <= last.saturating_add(1));
            self.queue_draw();
        }
        Some(if y > 0.0 && max_y > 0.0 && y >= max_y - 0.5 {
            layout.count - 1
        } else {
            first
        })
    }

    pub fn page_top(&self, index: u32) -> f64 {
        self.imp()
            .layout
            .borrow()
            .as_ref()
            .map_or(MARGIN, |l| l.top(index, self.imp().zoom.get()))
    }

    pub fn measured(&self, index: u32) -> Option<PageSize> {
        self.imp().layout.borrow().as_ref()?.measured(index)
    }

    pub fn needs_size(&self, index: u32) -> bool {
        self.measured(index).is_none() && !self.imp().failed_sizes.borrow().contains(&index)
    }

    pub fn failed_size(&self, index: u32) {
        self.imp().failed_sizes.borrow_mut().insert(index);
    }

    pub fn sheet_size(&self, index: u32) -> Option<PageSize> {
        let layout = self.imp().layout.borrow();
        let layout = layout.as_ref()?;
        (index < layout.count).then(|| layout.size(index))
    }

    pub fn content_extent(&self) -> Option<(f64, f64)> {
        Some(
            self.imp()
                .layout
                .borrow()
                .as_ref()?
                .extent(self.imp().zoom.get()),
        )
    }

    pub fn anchor(&self, x: f64, y: f64) -> Option<(u32, f64, f64)> {
        let layout = self.imp().layout.borrow();
        let layout = layout.as_ref()?;
        let zoom = self.imp().zoom.get();
        let index = layout.page_at(y, zoom);
        let left = page_left(f64::from(self.width()), layout.size(index).width * zoom);
        Some((
            index,
            (x - left) / zoom,
            (y - layout.top(index, zoom)) / zoom,
        ))
    }

    pub fn page_point(&self, x: f64, y: f64) -> Option<(u32, f64, f64)> {
        let layout = self.imp().layout.borrow();
        let layout = layout.as_ref()?;
        let zoom = self.imp().zoom.get();
        let index = layout.page_at(y, zoom);
        let size = layout.measured(index)?;
        let x = (x - page_left(f64::from(self.width()), size.width * zoom)) / zoom;
        let y = (y - layout.top(index, zoom)) / zoom;
        ((0.0..size.width).contains(&x) && (0.0..size.height).contains(&y)).then_some((index, x, y))
    }

    pub fn set_overlay(&self, overlay: Overlay) {
        self.imp().overlay.replace(overlay);
    }

    pub fn caret_location(&self) -> Option<gdk::Rectangle> {
        let caret = self.imp().overlay.borrow().caret?;
        let size = self.measured(caret.page)?;
        let zoom = self.imp().zoom.get();
        Some(gdk::Rectangle::new(
            (page_left(f64::from(self.width()), size.width * zoom) + caret.x * zoom).round() as i32,
            (self.page_top(caret.page) + caret.y * zoom).round() as i32,
            2,
            (caret.height * zoom).ceil() as i32,
        ))
    }

    pub fn set_accessible_page(&self, page: Option<Page>, text: &str) {
        if let Some(p) = page {
            self.set_accessible_label(p.index, p.count(), text);
        } else {
            self.update_property(&[
                gtk::accessible::Property::Label("문서"),
                gtk::accessible::Property::Description(""),
            ]);
        }
    }
    pub fn set_accessible_label(&self, index: u32, count: u32, text: &str) {
        let label = format!("문서 {}쪽, 전체 {}쪽", index + 1, count);
        self.update_property(&[
            gtk::accessible::Property::Label(&label),
            gtk::accessible::Property::Description(text),
        ]);
    }

    pub fn has_frame(&self, page: u32) -> bool {
        self.imp()
            .sheets
            .borrow()
            .get(&page)
            .is_some_and(|s| s.frame.is_some())
    }
    pub fn needs_frame(&self, page: Page, view: Viewport) -> bool {
        !self
            .imp()
            .sheets
            .borrow()
            .get(&page.index)
            .and_then(|s| s.attempted)
            .is_some_and(|(old, v)| old.same_content(page) && view == v)
    }
    pub fn mark_attempt(&self, page: Page, view: Viewport) {
        self.imp()
            .sheets
            .borrow_mut()
            .entry(page.index)
            .or_default()
            .attempted = Some((page, view));
    }

    pub fn set_frame(&self, page: Page, frame: Frame, view: Viewport, typing_band: bool) {
        let texture = gdk::MemoryTexture::new(
            frame.width,
            frame.height,
            gdk::MemoryFormat::R8g8b8a8Premultiplied,
            &glib::Bytes::from_owned(frame.pixels),
            frame.stride,
        );
        self.set_texture(
            page,
            texture.upcast(),
            frame.origin_x,
            frame.origin_y,
            view,
            typing_band,
        );
    }
    pub fn set_texture(
        &self,
        page: Page,
        texture: gdk::Texture,
        origin_x: i32,
        origin_y: i32,
        view: Viewport,
        typing_band: bool,
    ) {
        let width = texture.width();
        let height = texture.height();
        let unit = (1.0 / view.scale) as f32;
        let layer = Layer(
            texture,
            graphene::Rect::new(
                origin_x as f32 * unit,
                origin_y as f32 * unit,
                width as f32 * unit,
                height as f32 * unit,
            ),
        );
        let mut sheets = self.imp().sheets.borrow_mut();
        let sheet = sheets.entry(page.index).or_default();
        if typing_band {
            sheet.band = Some(layer)
        } else {
            sheet.frame = Some(layer);
            sheet.band = None;
            sheet.attempted = Some((page, view));
        }
        self.queue_draw();
    }
}
