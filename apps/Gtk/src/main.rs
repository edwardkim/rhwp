mod canvas;
mod file_store;
mod native;
mod ui_editing;
mod ui_features;
mod ui_objects;
mod ui_print;
mod ui_recent;
mod ui_recovery;
mod viewport;

use anyhow::{Result, bail};
use canvas::PageCanvas;
use gtk::prelude::*;
use gtk::{gio, glib};
use native::{
    Edit, EditReceipt, EditorView, Frame, ObjectCapabilities, Page, RecoveryFile, Worker,
};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::thread::JoinHandle;
use ui_features::{Feature, FeatureReply, FindPanel};
use viewport::{Rect, Viewport};

const APP_ID: &str = "kr.rhwp.GtkViewer";
const ZOOM_PERCENT: [u32; 9] = [50, 67, 80, 100, 125, 150, 200, 300, 400];
const DEFAULT_ZOOM: usize = 3;

#[derive(Clone)]
enum Work {
    Open(PathBuf),
    New,
    OpenRecovery(RecoveryFile),
    CaptureRecovery {
        page: Page,
        previous: Option<RecoveryFile>,
    },
    KeepOpened,
    ReadCapabilities,
    Accessibility(Page),
    Close,
    Page(u32),
    Render(Page, Viewport),
    TypingBand(Page, Viewport),
    Edit {
        page: u32,
        edit: Edit,
    },
    Save {
        page: u32,
        path: Option<PathBuf>,
    },
    Feature {
        page: Page,
        feature: Feature,
    },
}

enum Reply {
    Page(Page),
    Frame(Frame),
    Edited(EditReceipt),
    Feature(FeatureReply),
    Recovery(RecoveryFile),
    Accessibility(String),
    Done,
}

struct Backend {
    requests: SyncSender<Work>,
    stopped: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

impl Backend {
    fn start() -> Result<(Self, async_channel::Receiver<Result<Reply>>)> {
        let (requests, incoming) = sync_channel(1);
        let (outgoing, replies) = async_channel::bounded(1);
        let stopped = Arc::new(AtomicBool::new(false));
        let stop = stopped.clone();
        let thread = std::thread::Builder::new()
            .name("rhwp-native-owner".into())
            .spawn(move || {
                let mut worker = Worker::create().map_err(|error| format!("{error:#}"));
                let mut candidate = None;
                // The native ABI registry, response strings and buffers all belong
                // to this OS thread. GTK receives only owned copies of the pixels.
                while let Ok(work) = incoming.recv() {
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let response = execute(&mut worker, &mut candidate, work, &stop);
                    if stop.load(Ordering::Relaxed) || outgoing.send_blocking(response).is_err() {
                        break;
                    }
                }
            })?;
        Ok((
            Self {
                requests,
                stopped,
                thread,
            },
            replies,
        ))
    }

    fn stop(self) {
        self.stopped.store(true, Ordering::Relaxed);
        drop(self.requests);
        if self.thread.join().is_err() {
            eprintln!("Native 문서 worker가 비정상적으로 종료됐습니다.");
        }
    }
}

fn execute(
    worker: &mut Result<Worker, String>,
    candidate: &mut Option<Worker>,
    work: Work,
    stop: &AtomicBool,
) -> Result<Reply> {
    let worker = match worker {
        Ok(worker) => worker,
        Err(_) if matches!(work, Work::Close) => return Ok(Reply::Done),
        Err(error) => bail!("{error}"),
    };
    match work {
        Work::New => {
            drop(candidate.take());
            let mut opened = worker.sibling()?;
            let page = opened.new_blank(stop)?;
            *candidate = Some(opened);
            Ok(Reply::Page(page))
        }
        Work::Open(path) => {
            drop(candidate.take());
            let mut opened = worker.sibling()?;
            let page = opened.open(&path, stop)?;
            *candidate = Some(opened);
            Ok(Reply::Page(page))
        }
        Work::OpenRecovery(file) => {
            drop(candidate.take());
            let mut opened = worker.sibling()?;
            let receipt = opened.open_recovery(&file, stop)?;
            *candidate = Some(opened);
            Ok(Reply::Edited(receipt))
        }
        Work::CaptureRecovery { page, previous } => worker
            .capture_recovery(page, previous.as_ref(), stop)
            .map(Reply::Recovery),
        Work::ReadCapabilities => ui_objects::read_capabilities(worker).map(Reply::Feature),
        Work::Accessibility(page) => worker
            .accessibility_page(page, stop)
            .map(Reply::Accessibility),
        Work::KeepOpened => {
            let Some(opened) = candidate.take() else {
                bail!("열기를 완료할 문서가 없습니다.")
            };
            *worker = opened;
            Ok(Reply::Done)
        }
        Work::Close => {
            drop(candidate.take());
            worker.close_document(stop)?;
            Ok(Reply::Done)
        }
        Work::Page(index) => worker.page(index, stop).map(Reply::Page),
        Work::Render(page, view) => worker.render(page, view, stop).map(Reply::Frame),
        Work::TypingBand(page, view) => worker
            .render_typing_band(page, view, stop)
            .map(Reply::Frame),
        Work::Edit { page, edit } => worker.edit(edit, page, stop).map(Reply::Edited),
        Work::Save { page, path } => worker.save(path.as_deref(), page, stop).map(Reply::Edited),
        Work::Feature { page, feature } => {
            ui_features::execute(worker, page, feature, stop).map(Reply::Feature)
        }
    }
}

struct State {
    file_action: Option<Work>,
    keep_opened: bool,
    pending: Option<Work>,
    page: Option<Page>,
    requested_page: u32,
    rendered: Option<Viewport>,
    needs_typing_band: bool,
    zoom: usize,
    source: Option<PathBuf>,
    editor: EditorView,
    edits: VecDeque<(u32, Edit)>,
    feature: Option<Feature>,
    object_capabilities: ObjectCapabilities,
    needs_capabilities: bool,
    recovery_file: Option<RecoveryFile>,
    recovery_page: Option<Page>,
    capture_recovery: bool,
    needs_save_as: bool,
    accessibility_page: Option<Page>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            file_action: None,
            keep_opened: false,
            pending: None,
            page: None,
            requested_page: 0,
            rendered: None,
            needs_typing_band: false,
            zoom: DEFAULT_ZOOM,
            source: None,
            editor: EditorView::default(),
            edits: VecDeque::new(),
            feature: None,
            object_capabilities: ObjectCapabilities::default(),
            needs_capabilities: true,
            recovery_file: None,
            recovery_page: None,
            capture_recovery: false,
            needs_save_as: false,
            accessibility_page: None,
        }
    }
}

impl State {
    fn scale(&self) -> f64 {
        f64::from(ZOOM_PERCENT[self.zoom]) / 100.0
    }

    fn file_busy(&self) -> bool {
        self.file_action.is_some()
            || matches!(
                self.pending,
                Some(
                    Work::Open(_)
                        | Work::New
                        | Work::OpenRecovery(_)
                        | Work::Close
                        | Work::Save { .. }
                        | Work::Feature {
                            feature: Feature::Export { .. } | Feature::Print { .. },
                            ..
                        }
                )
            )
    }

    fn edit_busy(&self) -> bool {
        !self.edits.is_empty()
            || self.feature.is_some()
            || matches!(self.pending, Some(Work::Edit { .. } | Work::Feature { .. }))
    }

    fn placing_caret(&self) -> bool {
        self.edits
            .iter()
            .any(|(_, edit)| matches!(edit, Edit::Point { .. }))
            || matches!(
                self.pending,
                Some(Work::Edit {
                    edit: Edit::Point { .. },
                    ..
                })
            )
    }

    fn has_pending_composition(&self) -> bool {
        self.edits
            .iter()
            .any(|(_, edit)| matches!(edit, Edit::Preedit(text) if !text.is_empty()))
            || matches!(&self.pending, Some(Work::Edit { edit: Edit::Preedit(text), .. }) if !text.is_empty())
    }
}

struct Viewer {
    window: gtk::ApplicationWindow,
    scroller: gtk::ScrolledWindow,
    canvas: PageCanvas,
    empty: gtk::Label,
    status: gtk::Label,
    chooser: RefCell<Option<gtk::FileChooserNative>>,
    page_label: gtk::Label,
    zoom_label: gtk::Label,
    previous: gtk::Button,
    next: gtk::Button,
    zoom_out: gtk::Button,
    zoom_in: gtk::Button,
    backend: RefCell<Option<Backend>>,
    state: RefCell<State>,
    refresh_queued: Cell<bool>,
    im: gtk::IMMulticontext,
    resetting_ime: Cell<bool>,
    confirming_discard: Cell<bool>,
    close_approved: Cell<bool>,
    startup_recovery_checked: Cell<bool>,
    recent: ui_recent::RecentDocuments,
    find_panel: FindPanel,
    print_job: RefCell<Option<ui_print::PrintJob>>,
}

impl Viewer {
    fn new(app: &gtk::Application) -> Rc<Self> {
        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("RHWP")
            .default_width(980)
            .default_height(760)
            .build();
        let bar = gtk::HeaderBar::new();
        window.set_titlebar(Some(&bar));
        let open = gtk::Button::builder()
            .label("열기…")
            .tooltip_text("한글 파일 열기 (Ctrl+O)")
            .action_name("win.open")
            .build();
        bar.pack_start(&open);
        let menu = gio::Menu::new();
        menu.append(Some("새 문서"), Some("win.new"));
        menu.append(Some("열기…"), Some("win.open"));
        menu.append(Some("최근 문서…"), Some("win.recent-documents"));
        menu.append(Some("문서 닫기"), Some("win.close-document"));
        menu.append(Some("종료"), Some("win.quit"));
        bar.pack_end(
            &gtk::MenuButton::builder()
                .icon_name("open-menu-symbolic")
                .tooltip_text("파일 메뉴")
                .menu_model(&menu)
                .build(),
        );

        let controls = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        controls.set_halign(gtk::Align::Center);
        controls.set_margin_top(6);
        controls.set_margin_bottom(6);
        let previous = icon_button("go-previous-symbolic", "이전 쪽", "win.previous");
        let next = icon_button("go-next-symbolic", "다음 쪽", "win.next");
        let page_label = gtk::Label::new(None);
        page_label.set_width_chars(11);
        let zoom_out = icon_button("zoom-out-symbolic", "축소", "win.zoom-out");
        let zoom_in = icon_button("zoom-in-symbolic", "확대", "win.zoom-in");
        let zoom_label = gtk::Label::new(None);
        zoom_label.set_width_chars(5);
        let zoom_reset = gtk::Button::builder()
            .child(&zoom_label)
            .action_name("win.zoom-reset")
            .tooltip_text("배율 초기화 (Ctrl+0)")
            .build();
        controls.append(&previous);
        controls.append(&page_label);
        controls.append(&next);
        controls.append(&gtk::Separator::new(gtk::Orientation::Vertical));
        controls.append(&zoom_out);
        controls.append(&zoom_reset);
        controls.append(&zoom_in);

        let canvas = PageCanvas::new();
        // A focused canvas can be much larger than its viewport. Scroll to the
        // actual caret after edits, not to the focused canvas allocation.
        let viewport = gtk::Viewport::builder()
            .scroll_to_focus(false)
            .child(&canvas)
            .build();
        let scroller = gtk::ScrolledWindow::builder()
            .vexpand(true)
            .hexpand(true)
            .child(&viewport)
            .overlay_scrolling(false)
            .build();
        let empty = gtk::Label::builder()
            .label("HWP 또는 HWPX 파일을 열어 주세요.")
            .valign(gtk::Align::Center)
            .halign(gtk::Align::Center)
            .build();
        empty.set_can_target(false);
        let document_area = gtk::Overlay::new();
        let css = gtk::CssProvider::new();
        css.load_from_data(
            ".rhwp-document-area { background-color: alpha(@theme_fg_color, 0.09); }",
        );
        gtk::style_context_add_provider_for_display(
            &WidgetExt::display(&window),
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        document_area.add_css_class("rhwp-document-area");
        document_area.set_child(Some(&scroller));
        document_area.add_overlay(&empty);
        let status = gtk::Label::builder()
            .halign(gtk::Align::Center)
            .valign(gtk::Align::End)
            .xalign(0.0)
            .wrap(true)
            .margin_start(12)
            .margin_end(12)
            .margin_top(6)
            .margin_bottom(6)
            .visible(false)
            .build();
        let layout = gtk::Box::new(gtk::Orientation::Vertical, 0);
        layout.append(&controls);
        layout.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        let find_panel = FindPanel::new();
        layout.append(find_panel.widget());
        layout.append(&document_area);
        status.add_css_class("osd");
        document_area.add_overlay(&status);
        window.set_child(Some(&layout));

        let viewer = Rc::new(Self {
            window,
            scroller,
            canvas,
            empty,
            status,
            chooser: RefCell::new(None),
            page_label,
            zoom_label,
            previous,
            next,
            zoom_out,
            zoom_in,
            backend: RefCell::new(None),
            state: RefCell::new(State::default()),
            refresh_queued: Cell::new(false),
            im: gtk::IMMulticontext::new(),
            resetting_ime: Cell::new(false),
            confirming_discard: Cell::new(false),
            close_approved: Cell::new(false),
            startup_recovery_checked: Cell::new(false),
            recent: ui_recent::RecentDocuments(glib::user_data_dir().join("rhwp-gtk")),
            find_panel,
            print_job: RefCell::new(None),
        });
        viewer.attach_editing(app, &menu);
        viewer.attach_features(app, &menu);
        viewer.attach_objects(app, &menu);
        viewer.attach_recovery(app, &menu);
        viewer.attach_print(app, &menu);
        let help = gio::Menu::new();
        help.append(Some("RHWP 정보"), Some("win.about"));
        menu.append_section(None, &help);
        viewer.action(app, "about", &[], |ui| {
            gtk::show_about_dialog(
                Some(&ui.window),
                &[
                    ("program-name", &"RHWP"),
                    ("version", &env!("CARGO_PKG_VERSION")),
                    ("logo-icon-name", &APP_ID),
                    ("license-type", &gtk::License::MitX11),
                    ("website", &"https://github.com/edwardkim/rhwp"),
                ],
            );
        });
        viewer.action(app, "open", &["<Primary>o"], Self::choose_file);
        viewer.action(app, "recent-documents", &[], Self::choose_recent);
        viewer.action(app, "new", &["<Primary>n"], |ui| ui.file_action(Work::New));
        viewer.action(app, "close-document", &["<Primary>w"], |ui| {
            ui.file_action(Work::Close)
        });
        viewer.action(app, "quit", &["<Primary>q"], |ui| ui.window.close());
        viewer.action(app, "previous", &["Page_Up"], |ui| ui.change_page(-1));
        viewer.action(app, "next", &["Page_Down"], |ui| ui.change_page(1));
        viewer.action(app, "zoom-out", &["<Primary>minus"], |ui| {
            ui.change_zoom(-1)
        });
        viewer.action(app, "zoom-in", &["<Primary>plus", "<Primary>equal"], |ui| {
            ui.change_zoom(1)
        });
        viewer.action(app, "zoom-reset", &["<Primary>0"], |ui| {
            ui.set_zoom(DEFAULT_ZOOM)
        });
        for adjustment in [viewer.scroller.hadjustment(), viewer.scroller.vadjustment()] {
            let weak = Rc::downgrade(&viewer);
            adjustment.connect_changed(move |_| {
                if let Some(viewer) = weak.upgrade() {
                    viewer.queue_refresh();
                }
            });
            let weak = Rc::downgrade(&viewer);
            adjustment.connect_value_changed(move |_| {
                if let Some(viewer) = weak.upgrade() {
                    viewer.queue_refresh();
                }
            });
        }
        let weak = Rc::downgrade(&viewer);
        viewer.canvas.connect_scale_factor_notify(move |_| {
            if let Some(viewer) = weak.upgrade() {
                viewer.queue_refresh();
            }
        });
        match Backend::start() {
            Ok((backend, replies)) => {
                viewer.backend.replace(Some(backend));
                let weak = Rc::downgrade(&viewer);
                glib::spawn_future_local(async move {
                    while let Ok(reply) = replies.recv().await {
                        let Some(viewer) = weak.upgrade() else { break };
                        viewer.finish_work(reply);
                    }
                });
            }
            Err(error) => {
                viewer.show_status(&format!("문서 worker를 시작할 수 없습니다. {error:#}"))
            }
        }
        viewer.refresh_controls();
        viewer
    }

    fn action(
        self: &Rc<Self>,
        app: &gtk::Application,
        name: &str,
        keys: &[&str],
        run: fn(&Rc<Self>),
    ) {
        let action = gio::SimpleAction::new(name, None);
        let weak = Rc::downgrade(self);
        action.connect_activate(move |_, _| {
            if let Some(viewer) = weak.upgrade() {
                run(&viewer);
            }
        });
        self.window.add_action(&action);
        app.set_accels_for_action(&format!("win.{name}"), keys);
    }

    fn choose_file(self: &Rc<Self>) {
        if let Some(chooser) = self.chooser.borrow().as_ref() {
            chooser.show();
            return;
        }
        let chooser = gtk::FileChooserNative::builder()
            .title("한글 파일 열기")
            .transient_for(&self.window)
            .modal(true)
            .action(gtk::FileChooserAction::Open)
            .accept_label("열기")
            .cancel_label("취소")
            .build();
        let filter = gtk::FileFilter::new();
        filter.set_name(Some("한글 문서 (HWP, HWPX)"));
        for pattern in ["*.hwp", "*.hwpx", "*.HWP", "*.HWPX"] {
            filter.add_pattern(pattern);
        }
        chooser.add_filter(&filter);
        let weak = Rc::downgrade(self);
        chooser.connect_response(move |dialog, response| {
            let Some(viewer) = weak.upgrade() else { return };
            viewer.chooser.take();
            if response == gtk::ResponseType::Accept {
                if let Some(path) = dialog.file().and_then(|file| file.path()) {
                    viewer.file_action(Work::Open(path));
                } else {
                    viewer.show_status("로컬 문서 경로를 확인할 수 없습니다.");
                }
            }
        });
        self.chooser.replace(Some(chooser.clone()));
        chooser.show();
    }

    fn file_action(self: &Rc<Self>, work: Work) {
        if self.state.borrow().file_busy() {
            self.show_status("현재 문서 작업이 끝난 뒤 다시 시도해 주세요.");
            return;
        }
        if self.has_unsaved_edits() {
            self.confirm_discard(move |viewer| viewer.begin_file_action(work));
        } else {
            self.begin_file_action(work);
        }
    }

    fn begin_file_action(self: &Rc<Self>, work: Work) {
        self.show_status(match work {
            Work::New => "새 문서를 만드는 중…",
            Work::Open(_) | Work::OpenRecovery(_) => "문서를 여는 중…",
            Work::Save { .. } => "문서를 저장하는 중…",
            _ => "",
        });
        self.state.borrow_mut().file_action = Some(work);
        self.refresh_controls();
        self.queue_refresh();
    }

    fn change_page(self: &Rc<Self>, delta: i32) {
        let displayed = {
            let mut state = self.state.borrow_mut();
            if state.file_busy() || state.edit_busy() {
                return;
            }
            let Some(page) = state.page else { return };
            let next = state
                .requested_page
                .saturating_add_signed(delta)
                .min(page.count() - 1);
            if state.requested_page == next {
                return;
            }
            state.requested_page = next;
            state.rendered = None;
            (next == page.index).then_some(page)
        };
        self.set_canvas_page(displayed);
        self.show_status("");
        self.reset_scroll();
        self.refresh_controls();
        self.queue_refresh();
    }

    fn change_zoom(self: &Rc<Self>, delta: isize) {
        let zoom = self
            .state
            .borrow()
            .zoom
            .saturating_add_signed(delta)
            .min(ZOOM_PERCENT.len() - 1);
        self.set_zoom(zoom);
    }

    fn set_zoom(self: &Rc<Self>, zoom: usize) {
        let (page, scale) = {
            let mut state = self.state.borrow_mut();
            if state.file_busy() {
                return;
            }
            let Some(page) = state.page else { return };
            if state.zoom == zoom {
                return;
            }
            let old_scale = state.scale();
            state.zoom = zoom;
            state.rendered = None;
            (
                if state.requested_page == page.index {
                    Some(page)
                } else {
                    None
                },
                state.scale() / old_scale,
            )
        };
        let x = self.scroller.hadjustment().value();
        let y = self.scroller.vadjustment().value();
        self.set_canvas_page(page);
        let weak = Rc::downgrade(self);
        self.canvas.add_tick_callback(move |_, _| {
            if let Some(viewer) = weak.upgrade() {
                let state = viewer.state.borrow();
                if state.zoom == zoom
                    && state
                        .page
                        .is_some_and(|page| page.index == state.requested_page)
                {
                    viewer.scroller.hadjustment().set_value(x * scale);
                    viewer.scroller.vadjustment().set_value(y * scale);
                }
            }
            glib::ControlFlow::Break
        });
        self.refresh_controls();
        self.queue_refresh();
    }

    fn set_canvas_page(&self, page: Option<Page>) {
        self.canvas
            .set_page(page.map(|page| page.size), self.state.borrow().scale());
        self.refresh_overlay(page);
        let current = self.state.borrow().accessibility_page;
        if !current
            .zip(page)
            .is_some_and(|(loaded, displayed)| loaded.same_content(displayed))
        {
            self.canvas.set_accessible_page(page, "");
        }
    }

    fn reset_scroll(&self) {
        self.scroller.hadjustment().set_value(0.0);
        self.scroller.vadjustment().set_value(0.0);
    }

    fn refresh_controls(&self) {
        let state = self.state.borrow();
        let usable = !state.file_busy();
        if let Some(page) = state.page {
            self.page_label
                .set_label(&format!("{} / {}", state.requested_page + 1, page.count()));
            self.previous
                .set_sensitive(usable && state.requested_page > 0);
            self.next
                .set_sensitive(usable && state.requested_page + 1 < page.count());
        } else {
            self.page_label.set_label("—");
            self.previous.set_sensitive(false);
            self.next.set_sensitive(false);
        }
        self.zoom_label
            .set_label(&format!("{}%", ZOOM_PERCENT[state.zoom]));
        self.zoom_out
            .set_sensitive(usable && state.page.is_some() && state.zoom > 0);
        self.zoom_in
            .set_sensitive(usable && state.page.is_some() && state.zoom + 1 < ZOOM_PERCENT.len());
        drop(state);
        self.refresh_object_actions();
    }

    fn show_status(&self, message: &str) {
        self.status.set_label(message);
        self.status.set_visible(!message.is_empty());
    }

    fn visible(&self, page: Page, zoom: f64) -> Option<Viewport> {
        let horizontal = self.scroller.hadjustment();
        let vertical = self.scroller.vadjustment();
        Viewport::visible(
            page.size,
            Rect {
                x: horizontal.value(),
                y: vertical.value(),
                width: horizontal.page_size(),
                height: vertical.page_size(),
            },
            zoom,
            f64::from(self.canvas.scale_factor()),
        )
    }

    fn queue_refresh(self: &Rc<Self>) {
        if self.refresh_queued.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        glib::idle_add_local_once(move || {
            if let Some(viewer) = weak.upgrade() {
                viewer.refresh_queued.set(false);
                viewer.refresh();
            }
        });
    }

    fn refresh(&self) {
        let mut state = self.state.borrow_mut();
        if state.pending.is_some() {
            return;
        }
        let work = if std::mem::take(&mut state.keep_opened) {
            Work::KeepOpened
        } else if let Some((page, edit)) = state.edits.pop_front() {
            Work::Edit { page, edit }
        } else if let Some((page, feature)) = state.page.zip(state.feature.take()) {
            Work::Feature { page, feature }
        } else if let Some(action) = state.file_action.take() {
            action
        } else if let Some(page) = state
            .page
            .filter(|_| std::mem::take(&mut state.capture_recovery))
        {
            Work::CaptureRecovery {
                page,
                previous: state.recovery_file.clone(),
            }
        } else if state.page.is_some() && std::mem::take(&mut state.needs_capabilities) {
            Work::ReadCapabilities
        } else if let Some(page) = state.page {
            if page.index != state.requested_page {
                Work::Page(state.requested_page)
            } else {
                let Some(view) = self.visible(page, state.scale()) else {
                    return;
                };
                if std::mem::take(&mut state.needs_typing_band)
                    && self.canvas.has_frame()
                    && let Some(caret) = state
                        .editor
                        .overlay
                        .caret
                        .filter(|caret| caret.page == page.index)
                    && let Some(band) = view.caret_band(caret.x, caret.y, caret.height)
                {
                    Work::TypingBand(page, band)
                } else if state.rendered != Some(view) {
                    Work::Render(page, view)
                } else if !state.editor.composing
                    && state
                        .accessibility_page
                        .is_none_or(|loaded| !loaded.same_content(page))
                {
                    state.accessibility_page = Some(page);
                    Work::Accessibility(page)
                } else {
                    return;
                }
            }
        } else {
            return;
        };
        let sent = self
            .backend
            .borrow()
            .as_ref()
            .is_some_and(|backend| backend.requests.try_send(work.clone()).is_ok());
        if sent {
            state.pending = Some(work);
        } else {
            self.show_status("문서 worker에 연결할 수 없습니다.");
        }
    }

    fn finish_work(self: &Rc<Self>, reply: Result<Reply>) {
        let Some(work) = self.state.borrow_mut().pending.take() else {
            return;
        };
        // If a newer file was requested, none of the previous file's replies
        // may populate the canvas or update the title and controls.
        if self.state.borrow().file_action.is_some()
            && matches!(
                work,
                Work::Open(_)
                    | Work::OpenRecovery(_)
                    | Work::New
                    | Work::Page(_)
                    | Work::Render(..)
                    | Work::TypingBand(..)
            )
        {
            self.queue_refresh();
            return;
        }
        match work {
            Work::New => match reply {
                Ok(Reply::Page(page)) => {
                    self.adopt_opened_page(page, PathBuf::from("새 문서.hwpx"), true)
                }
                result => self.show_status(&failure("새 문서를 만들 수 없습니다.", result)),
            },
            Work::Open(path) => match reply {
                Ok(Reply::Page(page)) => self.adopt_opened_page(page, path, false),
                result => self.show_status(&failure("문서를 열 수 없습니다.", result)),
            },
            Work::OpenRecovery(file) => match reply {
                Ok(Reply::Edited(receipt)) => {
                    let mut state = self.state.borrow_mut();
                    state.keep_opened = true;
                    state.zoom = DEFAULT_ZOOM;
                    state.source = Some(PathBuf::from(file.display_name()));
                    state.needs_save_as = true;
                    state.recovery_file = Some(file);
                    state.recovery_page = Some(receipt.page);
                    state.capture_recovery = false;
                    drop(state);
                    self.reset_ime();
                    self.find_panel.clear();
                    self.empty.set_visible(false);
                    self.reset_scroll();
                    self.apply_edit_receipt(receipt);
                    self.show_status("복구한 문서를 다른 이름으로 저장해 주세요.");
                }
                result => self.show_status(&failure("복구 문서를 열 수 없습니다.", result)),
            },
            Work::CaptureRecovery { page, .. } => match reply {
                Ok(Reply::Recovery(file)) => {
                    let mut state = self.state.borrow_mut();
                    state.recovery_file = Some(file);
                    state.recovery_page = Some(page);
                }
                result => self.show_status(&failure("자동 복구 사본을 만들 수 없습니다.", result)),
            },
            Work::KeepOpened => match reply {
                Ok(Reply::Done) => self.remember_current_document(),
                result => self.show_status(&failure("문서 열기를 완료할 수 없습니다.", result)),
            },
            Work::Close => match reply {
                Ok(Reply::Done) => {
                    self.clear_recovery();
                    let mut state = self.state.borrow_mut();
                    state.page = None;
                    state.requested_page = 0;
                    state.rendered = None;
                    state.zoom = DEFAULT_ZOOM;
                    state.source = None;
                    state.needs_save_as = false;
                    state.editor = EditorView::default();
                    drop(state);
                    self.reset_ime();
                    self.find_panel.clear();
                    self.update_document_title();
                    self.empty.set_visible(true);
                    self.set_canvas_page(None);
                    self.reset_scroll();
                }
                result => self.show_status(&failure("문서를 닫을 수 없습니다.", result)),
            },
            Work::Page(index) => {
                if index == self.state.borrow().requested_page {
                    match reply {
                        Ok(Reply::Page(page)) => self.adopt_page(page),
                        result => {
                            let mut state = self.state.borrow_mut();
                            let current = state.page;
                            state.requested_page = current.map_or(0, |page| page.index);
                            drop(state);
                            self.set_canvas_page(current);
                            self.show_status(&failure("쪽을 열 수 없습니다.", result));
                        }
                    }
                }
            }
            Work::Accessibility(page) => {
                let state = self.state.borrow();
                if state.page.is_some_and(|visible| visible.same_content(page))
                    && state.requested_page == page.index
                    && !state.editor.composing
                    && let Ok(Reply::Accessibility(text)) = reply
                {
                    self.canvas.set_accessible_page(Some(page), &text);
                }
            }
            Work::Feature {
                feature: Feature::Print { .. },
                ..
            } => match reply {
                Ok(Reply::Feature(reply)) => self.apply_feature_reply(reply),
                result => {
                    self.print_job.take();
                    self.show_status(&failure("인쇄를 준비할 수 없습니다.", result));
                }
            },
            Work::Feature { .. } | Work::ReadCapabilities => match reply {
                Ok(Reply::Feature(reply)) => self.apply_feature_reply(reply),
                result => self.show_status(&failure("명령을 실행할 수 없습니다.", result)),
            },
            Work::Edit { edit, .. } => match reply {
                Ok(Reply::Edited(receipt)) => {
                    let typing = matches!(edit, Edit::Insert(_) | Edit::Preedit(_));
                    self.apply_edit_receipt_with_typing(receipt, typing);
                }
                result => self.show_status(&failure("편집할 수 없습니다.", result)),
            },
            Work::Save { path, .. } => match reply {
                Ok(Reply::Edited(receipt)) => {
                    let saved = receipt.error.is_none();
                    if saved && let Some(path) = path {
                        let mut state = self.state.borrow_mut();
                        state.source = Some(path);
                        state.needs_save_as = false;
                    }
                    self.apply_edit_receipt(receipt);
                    if saved {
                        self.remember_current_document();
                        self.clear_recovery();
                        self.show_status("저장했습니다.");
                    }
                }
                result => self.show_status(&failure("저장할 수 없습니다.", result)),
            },
            Work::TypingBand(page, band) => {
                let state = self.state.borrow();
                if state.requested_page == page.index
                    && state.page.is_some_and(|current| current.same_content(page))
                    && let Some(caret) = state.editor.overlay.caret
                    && self
                        .visible(page, state.scale())
                        .and_then(|view| view.caret_band(caret.x, caret.y, caret.height))
                        == Some(band)
                    && let Ok(Reply::Frame(frame)) = reply
                {
                    self.canvas.set_frame(frame, band, true);
                }
            }
            Work::Render(page, view) => {
                let mut state = self.state.borrow_mut();
                if state.requested_page == page.index
                    && state.page.is_some_and(|current| current.same_content(page))
                    && self.visible(page, state.scale()) == Some(view)
                {
                    // A failed viewport can be retried by resizing, scrolling, or
                    // changing zoom without repeatedly running the same request.
                    state.rendered = Some(view);
                    drop(state);
                    match reply {
                        Ok(Reply::Frame(frame)) => {
                            self.canvas.set_frame(frame, view, false);
                            self.update_ime_location();
                        }
                        result => {
                            self.set_canvas_page(Some(page));
                            self.show_status(&failure("문서를 그릴 수 없습니다.", result));
                        }
                    }
                }
            }
        }
        self.refresh_controls();
        self.queue_refresh();
    }

    fn adopt_opened_page(&self, page: Page, path: PathBuf, needs_save_as: bool) {
        self.clear_recovery();
        let mut state = self.state.borrow_mut();
        // Promote only a still-current open before requesting its pages.
        state.keep_opened = true;
        state.zoom = DEFAULT_ZOOM;
        state.source = Some(path);
        state.needs_save_as = needs_save_as;
        state.editor = EditorView::default();
        drop(state);
        self.reset_ime();
        self.find_panel.clear();
        self.update_document_title();
        self.reset_scroll();
        self.adopt_page(page);
    }

    fn adopt_page(&self, page: Page) {
        let mut state = self.state.borrow_mut();
        state.page = Some(page);
        state.requested_page = page.index;
        state.rendered = None;
        drop(state);
        self.empty.set_visible(false);
        self.show_status("");
        self.set_canvas_page(Some(page));
    }
}

fn icon_button(icon: &str, label: &str, action: &str) -> gtk::Button {
    let button = gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(label)
        .action_name(action)
        .build();
    button.update_property(&[gtk::accessible::Property::Label(label)]);
    button
}

fn failure(prefix: &str, reply: Result<Reply>) -> String {
    match reply {
        Err(error) => format!("{prefix} {error:#}"),
        Ok(_) => format!("{prefix} 문서 worker에서 예기치 않은 응답을 받았습니다."),
    }
}

fn ensure_viewer(app: &gtk::Application, viewer: &RefCell<Option<Rc<Viewer>>>) -> Rc<Viewer> {
    viewer
        .borrow_mut()
        .get_or_insert_with(|| Viewer::new(app))
        .clone()
}

fn main() -> glib::ExitCode {
    gio::resources_register_include!("icons.gresource").expect("invalid GTK application icons");
    let app = gtk::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    app.connect_startup(|_| gtk::Window::set_default_icon_name(APP_ID));
    let viewer = Rc::new(RefCell::new(None));
    let activated = viewer.clone();
    app.connect_activate(move |app| {
        let viewer = ensure_viewer(app, &activated);
        viewer.window.present();
        viewer.prompt_startup_recovery();
    });
    let opened = viewer.clone();
    app.connect_open(move |app, files, _| {
        let viewer = ensure_viewer(app, &opened);
        viewer.startup_recovery_checked.set(true);
        viewer.window.present();
        if let Some(path) = files.first().and_then(|file| file.path()) {
            viewer.file_action(Work::Open(path));
        } else {
            viewer.show_status("로컬 문서 경로를 확인할 수 없습니다.");
        }
    });
    let exit = app.run();
    if let Some(backend) = viewer.take().and_then(|viewer| viewer.backend.take()) {
        backend.stop();
    }
    exit
}
