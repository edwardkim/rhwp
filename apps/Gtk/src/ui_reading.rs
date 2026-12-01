use super::{
    Edit, Page, Viewer,
    native::{PageText, Selection},
};
use gtk::{gio, glib, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// GTK 4.8 exposes the full AT-SPI Text selection API on GtkEditable.
pub(super) struct ReadingPanel {
    pub frame: gtk::Frame,
    heading: gtk::Label,
    paragraphs: gtk::DropDown,
    text: gtk::Entry,
    current: RefCell<Option<(Page, PageText)>>,
    updating: Cell<bool>,
    reload: Cell<bool>,
    change: Cell<u64>,
    awaiting: RefCell<Option<Selection>>,
}

impl ReadingPanel {
    pub fn new() -> Self {
        let frame = gtk::Frame::builder()
            .halign(gtk::Align::Center)
            .valign(gtk::Align::End)
            .margin_bottom(20)
            .margin_start(12)
            .margin_end(12)
            .visible(false)
            .build();
        frame.add_css_class("background");
        frame.add_css_class("card");
        let heading = gtk::Label::new(Some("본문 텍스트 읽기"));
        let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
        content.set_margin_top(16);
        content.set_margin_bottom(16);
        content.set_margin_start(16);
        content.set_margin_end(16);
        let paragraphs = gtk::DropDown::from_strings(&[]);
        paragraphs.update_property(&[gtk::accessible::Property::Label("읽을 문단")]);
        let text = gtk::Entry::builder()
            .editable(false)
            .hexpand(true)
            .sensitive(false)
            .placeholder_text("현재 쪽을 읽는 중…")
            .build();
        text.update_property(&[gtk::accessible::Property::Label("문단 텍스트")]);
        content.append(&heading);
        content.append(&paragraphs);
        content.append(&text);
        let close = gtk::Button::with_label("닫기");
        close.set_halign(gtk::Align::End);
        close.set_action_name(Some("win.close-reading"));
        content.append(&close);
        frame.set_child(Some(&content));
        Self {
            frame,
            heading,
            paragraphs,
            text,
            current: RefCell::new(None),
            updating: Cell::new(false),
            reload: Cell::new(false),
            change: Cell::new(0),
            awaiting: RefCell::default(),
        }
    }

    pub fn clear(&self) {
        self.current.take();
        self.awaiting.take();
        self.updating.set(true);
        self.change.set(self.change.get().wrapping_add(1));
        self.text.set_text("");
        self.text.set_placeholder_text(Some("현재 쪽을 읽는 중…"));
        self.text.set_sensitive(false);
        self.paragraphs.set_model(None::<&gtk::StringList>);
        self.updating.set(false);
    }

    pub fn unavailable(&self, page: Page) {
        self.clear();
        self.heading.set_label(&format!(
            "본문 텍스트 읽기 · {} / {}쪽",
            page.index + 1,
            page.count()
        ));
        self.text
            .set_placeholder_text(Some("문서 엔진에서 이 쪽의 텍스트를 가져올 수 없습니다."));
    }

    pub fn invalidate(&self, page: Option<Page>) {
        if self
            .current
            .borrow()
            .as_ref()
            .is_some_and(|(old, _)| page.is_none_or(|p| !p.same_content(*old)))
        {
            self.clear();
        }
        if page.is_none() {
            self.frame.set_visible(false);
        }
    }

    pub fn load(&self, page: Page, data: PageText, selection: Option<&Selection>) {
        self.change.set(self.change.get().wrapping_add(1));
        self.reload.set(true);
        self.current.replace(Some((page, data)));
        self.heading.set_label(&format!(
            "본문 텍스트 읽기 · {} / {}쪽",
            page.index + 1,
            page.count()
        ));
        self.update(selection, true);
    }

    pub fn acknowledged(&self, attempted: &Selection) {
        if self.awaiting.borrow().as_ref() == Some(attempted) {
            self.awaiting.take();
        }
    }

    pub fn update(&self, selection: Option<&Selection>, follow: bool) {
        if !self.frame.is_visible() || self.updating.get() || self.awaiting.borrow().is_some() {
            return;
        }
        let current = self.current.borrow();
        let Some((_, data)) = current.as_ref() else {
            return;
        };
        self.updating.set(true);
        if self.reload.replace(false) {
            let titles = data.titles();
            self.text.set_placeholder_text(Some(if titles.is_empty() {
                "읽을 문단이 없습니다."
            } else {
                "빈 문단"
            }));
            let labels: Vec<_> = titles.iter().map(String::as_str).collect();
            self.paragraphs
                .set_model(Some(&gtk::StringList::new(&labels)));
        }
        if follow && let Some(row) = selection.and_then(|s| data.focused(s)) {
            self.paragraphs.set_selected(row as u32);
        }
        let index = self.paragraphs.selected() as usize;
        let text = data.text(index);
        self.text.set_sensitive(text.is_some());
        if self.text.text().as_str() != text.unwrap_or_default() {
            self.text.set_text(text.unwrap_or_default());
        }
        let offsets = selection
            .and_then(|s| data.offsets(index, s))
            .unwrap_or((0, 0));
        if self.marks() != offsets {
            self.text.select_region(offsets.0, offsets.1);
        }
        self.updating.set(false);
    }

    pub fn has_focus(&self) -> bool {
        self.frame
            .root()
            .and_then(|root| root.focus())
            .is_some_and(|widget| widget.is_ancestor(&self.frame))
    }

    fn marks(&self) -> (i32, i32) {
        let focus = self.text.position();
        let anchor = self
            .text
            .selection_bounds()
            .map_or(focus, |(a, b)| if a == focus { b } else { a });
        (anchor, focus)
    }
}

impl Viewer {
    pub(super) fn attach_reading(self: &Rc<Self>, app: &gtk::Application, menu: &gio::Menu) {
        menu.append(Some("본문 텍스트 읽기…"), Some("win.read-text"));
        self.action(app, "read-text", &["F7"], |ui| {
            let state = ui.state.borrow();
            if state.page.is_none() || state.file_busy() {
                return;
            }
            ui.reader.frame.set_visible(true);
            ui.reader.paragraphs.grab_focus();
            ui.reader.update(state.editor.selection.as_ref(), true);
        });
        self.action(app, "close-reading", &[], |ui| {
            ui.reader.frame.set_visible(false);
            ui.canvas.grab_focus();
        });
        let weak = Rc::downgrade(self);
        self.reader.paragraphs.connect_selected_notify(move |_| {
            if let Some(ui) = weak.upgrade()
                && !ui.reader.updating.get()
            {
                ui.reader.awaiting.take();
                ui.reader.change.set(ui.reader.change.get().wrapping_add(1));
                ui.reader
                    .update(ui.state.borrow().editor.selection.as_ref(), false);
            }
        });
        let editable = self
            .reader
            .text
            .delegate()
            .expect("GtkEntry must delegate to GtkText");
        for signal in ["cursor-position", "selection-bound"] {
            let weak = Rc::downgrade(self);
            editable.connect_notify_local(Some(signal), move |_, _| {
                if let Some(ui) = weak.upgrade() {
                    ui.reader_marks_changed();
                }
            });
        }
    }

    fn reader_marks_changed(self: &Rc<Self>) {
        if self.reader.updating.get() || !self.reader.frame.is_visible() {
            return;
        }
        let current = self.reader.current.borrow();
        let Some((page, data)) = current.as_ref() else {
            return;
        };
        let page = *page;
        let (anchor, focus) = self.reader.marks();
        let Some(selection) =
            data.selection(self.reader.paragraphs.selected() as usize, anchor, focus)
        else {
            return;
        };
        self.reader.awaiting.replace(Some(selection.clone()));
        let serial = self.reader.change.get().wrapping_add(1);
        self.reader.change.set(serial);
        let weak = Rc::downgrade(self);
        // Keep the latest user gesture while earlier commands return asynchronously.
        glib::idle_add_local_once(move || {
            let Some(ui) = weak.upgrade() else { return };
            let panel = &ui.reader;
            if serial != panel.change.get() {
                return;
            }
            let state = ui.state.borrow();
            if !panel.frame.is_visible()
                || !state.page.is_some_and(|active| active.same_content(page))
                || state.requested_page != page.index
                || state.file_busy()
                || state.editor.composing
                || (state.editor.selection.as_ref() == Some(&selection) && !state.edit_busy())
            {
                panel.acknowledged(&selection);
                return;
            }
            drop(state);
            ui.queue_edit(Edit::Accessible(page, selection));
        });
    }
}
