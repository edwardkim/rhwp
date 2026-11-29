use crate::native::{Frame, Overlay, PageSize};
use crate::viewport::{MARGIN, Viewport, page_left};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene};

mod imp {
    use super::*;
    use std::cell::{Cell, RefCell};

    type Texture = (gdk::MemoryTexture, graphene::Rect);

    #[derive(Default)]
    pub struct PageCanvas {
        pub(super) size: Cell<Option<(f64, f64)>>,
        pub(super) overlay: RefCell<Option<(u32, f64, Overlay)>>,
        pub(super) texture: RefCell<Option<Texture>>,
        pub(super) typing_band: RefCell<Option<Texture>>,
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
    impl ObjectImpl for PageCanvas {}

    impl WidgetImpl for PageCanvas {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let Some((width, height)) = self.size.get() else {
                return;
            };
            let left = page_left(f64::from(self.obj().width()), width) as f32;
            let top = MARGIN as f32;
            let page = graphene::Rect::new(left, top, width as f32, height as f32);
            snapshot.append_color(&gdk::RGBA::WHITE, &page);
            snapshot.push_clip(&page);
            for layer in [&self.texture, &self.typing_band] {
                if let Some((texture, region)) = layer.borrow().as_ref() {
                    snapshot.append_texture(
                        texture,
                        &graphene::Rect::new(
                            left + region.x(),
                            top + region.y(),
                            region.width(),
                            region.height(),
                        ),
                    );
                }
            }
            snapshot.pop();
            if let Some((index, zoom, overlay)) = self.overlay.borrow().as_ref() {
                snapshot.push_clip(&page);
                for rect in overlay.rects.iter().filter(|rect| rect.page == *index) {
                    let rect = rect.bounds;
                    let highlight = graphene::Rect::new(
                        left + (rect.x * zoom) as f32,
                        top + (rect.y * zoom) as f32,
                        (rect.width * zoom) as f32,
                        (rect.height * zoom) as f32,
                    );
                    snapshot.append_color(&gdk::RGBA::new(0.16, 0.46, 0.91, 0.30), &highlight);
                }
                if let Some(caret) = overlay.caret.filter(|caret| caret.page == *index) {
                    let marker = graphene::Rect::new(
                        left + (caret.x * zoom) as f32,
                        top + (caret.y * zoom) as f32,
                        1.5,
                        (caret.height * zoom) as f32,
                    );
                    snapshot.append_color(&gdk::RGBA::new(0.06, 0.25, 0.55, 1.0), &marker);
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

    pub fn set_page(&self, size: Option<PageSize>, zoom: f64) {
        self.imp().texture.replace(None);
        self.imp().typing_band.replace(None);
        let size = size.map(|size| (size.width * zoom, size.height * zoom));
        self.imp().size.set(size);
        let (width, height) = size.unwrap_or_default();
        self.set_size_request(
            (width + MARGIN * 2.0).ceil() as i32,
            (height + MARGIN * 2.0).ceil() as i32,
        );
        self.queue_draw();
    }

    pub fn page_point(&self, x: f64, y: f64, zoom: f64) -> Option<(f64, f64)> {
        let (width, height) = self.imp().size.get()?;
        let x = x - page_left(f64::from(self.width()), width);
        let y = y - MARGIN;
        ((0.0..=width).contains(&x) && (0.0..=height).contains(&y)).then_some((x / zoom, y / zoom))
    }

    pub fn set_overlay(&self, page: Option<u32>, zoom: f64, overlay: Overlay) {
        self.imp()
            .overlay
            .replace(page.map(|page| (page, zoom, overlay)));
        self.queue_draw();
    }

    pub fn caret_location(&self) -> Option<gdk::Rectangle> {
        let (width, _) = self.imp().size.get()?;
        let overlay = self.imp().overlay.borrow();
        let (page, zoom, overlay) = overlay.as_ref()?;
        let caret = overlay.caret.filter(|caret| caret.page == *page)?;
        Some(gdk::Rectangle::new(
            (page_left(f64::from(self.width()), width) + caret.x * zoom).round() as i32,
            (MARGIN + caret.y * zoom).round() as i32,
            2,
            (caret.height * zoom).ceil() as i32,
        ))
    }

    pub fn set_accessible_page(&self, page: Option<crate::native::Page>, text: &str) {
        let label = page
            .map(|page| format!("문서 {}쪽, 전체 {}쪽", page.index + 1, page.count()))
            .unwrap_or_else(|| "문서".to_owned());
        self.update_property(&[
            gtk::accessible::Property::Label(&label),
            gtk::accessible::Property::Description(text),
        ]);
    }

    pub fn has_frame(&self) -> bool {
        self.imp().texture.borrow().is_some()
    }

    pub fn set_frame(&self, frame: Frame, view: Viewport, typing_band: bool) {
        let texture = gdk::MemoryTexture::new(
            frame.width,
            frame.height,
            gdk::MemoryFormat::R8g8b8a8Premultiplied,
            &glib::Bytes::from_owned(frame.pixels),
            frame.stride,
        );
        let factor = (view.zoom / view.scale) as f32;
        let placement = graphene::Rect::new(
            frame.origin_x as f32 * factor,
            frame.origin_y as f32 * factor,
            frame.width as f32 * factor,
            frame.height as f32 * factor,
        );
        if typing_band {
            self.imp().typing_band.replace(Some((texture, placement)));
        } else {
            self.imp().texture.replace(Some((texture, placement)));
            self.imp().typing_band.replace(None);
        }
        self.queue_draw();
    }
}
