mod canvas;
mod file_store;
mod gl_renderer;
mod native;
mod preview;
mod thumbnail;
mod ui_editing;
mod ui_features;
mod ui_objects;
mod ui_print;
mod ui_reading;
mod ui_recent;
mod ui_recovery;
mod ui_settings;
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
enum DocumentTransition {
    File(Box<Work>),
    CloseWindow,
}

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
    Render(Page, Viewport, bool),
    TypingBand(Page, Viewport, bool),
    Edit {
        page: u32,
        edit: Edit,
    },
    Save {
        page: u32,
        path: Option<PathBuf>,
        then: Option<DocumentTransition>,
    },
    Feature {
        page: Page,
        feature: Feature,
    },
}

enum Reply {
    Page(Page),
    Frame(Frame),
    Scene(native::graphics::Scene),
    GraphicsFailed(String),
    Edited(EditReceipt),
    Feature(FeatureReply),
    Recovery(RecoveryFile),
    Accessibility(native::PageText),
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
        Work::Render(page, view, gl) | Work::TypingBand(page, view, gl) => {
            if gl {
                match worker.scene(page, view.scale / view.zoom, stop) {
                    Ok(Some(scene)) => return Ok(Reply::Scene(scene)),
                    Ok(None) => {}
                    Err(e) => return Ok(Reply::GraphicsFailed(format!("{e:#}"))),
                }
            }
            if matches!(work, Work::TypingBand(..)) {
                worker
                    .render_typing_band(page, view, stop)
                    .map(Reply::Frame)
            } else {
                worker.render(page, view, stop).map(Reply::Frame)
            }
        }
        Work::Edit { page, edit } => worker.edit(edit, page, stop).map(Reply::Edited),
        Work::Save { page, path, .. } => {
            worker.save(path.as_deref(), page, stop).map(Reply::Edited)
        }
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
    needs_typing_band: bool,
    zoom: usize,
    source: Option<PathBuf>,
    editor: EditorView,
    cell_preview: Option<(Page, native::Overlay)>,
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
            needs_typing_band: false,
            zoom: DEFAULT_ZOOM,
            source: None,
            editor: EditorView::default(),
            cell_preview: None,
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
    empty: gtk::Box,
    home_recent: gtk::Box,
    preferences: Cell<ui_settings::Preferences>,
    status: gtk::Label,
    chooser: RefCell<Option<gtk::FileChooserNative>>,
    page_label: gtk::Label,
    toolbar: gtk::Box,
    restore_toolbar: gtk::Button,
    scroll_anchor: Cell<f64>,
    programmatic_scroll: Cell<bool>,
    zoom_label: gtk::Label,
    previous: gtk::Button,
    next: gtk::Button,
    zoom_out: gtk::Button,
    zoom_in: gtk::Button,
    backend: RefCell<Option<Backend>>,
    gpu: RefCell<Option<gl_renderer::GlRenderer>>,
    gpu_failed: Cell<bool>,
    state: RefCell<State>,
    refresh_queued: Cell<bool>,
    im: gtk::IMMulticontext,
    resetting_ime: Cell<bool>,
    confirming_transition: Cell<bool>,
    close_approved: Cell<bool>,
    startup_recovery_checked: Cell<bool>,
    recent: ui_recent::RecentDocuments,
    reader: ui_reading::ReadingPanel,
    find_panel: FindPanel,
    print_job: RefCell<Option<ui_print::PrintJob>>,
}

impl Viewer {
    fn new(app: &gtk::Application) -> Rc<Self> {
        let preferences = ui_settings::Preferences::load();
        preferences.apply_theme();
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
        let empty = gtk::Box::new(gtk::Orientation::Vertical, 10);
        empty.set_halign(gtk::Align::Center);
        empty.set_valign(gtk::Align::Center);
        let logo = gtk::Image::from_icon_name(APP_ID);
        logo.set_pixel_size(64);
        empty.append(&logo);
        empty.append(&gtk::Label::new(Some("HWP 또는 HWPX 파일을 열어 주세요.")));
        empty.append(
            &gtk::Button::builder()
                .label("문서 열기…")
                .action_name("win.open")
                .build(),
        );
        let home_recent = gtk::Box::new(gtk::Orientation::Vertical, 4);
        empty.append(&home_recent);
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
        let toolbar = gtk::Box::new(gtk::Orientation::Vertical, 0);
        toolbar.append(&controls);
        toolbar.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        layout.append(&toolbar);
        let restore_toolbar = gtk::Button::builder()
            .tooltip_text("문서 도구 막대 표시 (F6)")
            .action_name("win.show-toolbar")
            .halign(gtk::Align::End)
            .valign(gtk::Align::Start)
            .margin_end(18)
            .margin_top(6)
            .visible(false)
            .build();
        restore_toolbar.add_css_class("osd");
        document_area.add_overlay(&restore_toolbar);
        let find_panel = FindPanel::new();
        layout.append(find_panel.widget());
        layout.append(&document_area);
        status.add_css_class("osd");
        document_area.add_overlay(&status);
        window.set_child(Some(&layout));

        let reader = ui_reading::ReadingPanel::new();
        document_area.add_overlay(&reader.frame);
        let viewer = Rc::new(Self {
            reader,
            window,
            scroller,
            canvas,
            empty,
            home_recent,
            preferences: Cell::new(preferences),
            status,
            chooser: RefCell::new(None),
            page_label,
            toolbar,
            restore_toolbar,
            scroll_anchor: Cell::new(0.),
            programmatic_scroll: Cell::new(false),
            zoom_label,
            previous,
            next,
            zoom_out,
            zoom_in,
            backend: RefCell::new(None),
            gpu: RefCell::new(None),
            gpu_failed: Cell::new(false),
            state: RefCell::new(State::default()),
            refresh_queued: Cell::new(false),
            im: gtk::IMMulticontext::new(),
            resetting_ime: Cell::new(false),
            confirming_transition: Cell::new(false),
            close_approved: Cell::new(false),
            startup_recovery_checked: Cell::new(false),
            recent: ui_recent::RecentDocuments(glib::user_data_dir().join("rhwp-gtk")),
            find_panel,
            print_job: RefCell::new(None),
        });
        viewer.attach_zoom_gestures();
        viewer.attach_editing(app, &menu);
        viewer.attach_reading(app, &menu);
        viewer.attach_features(app, &menu);
        viewer.attach_objects(app, &menu);
        viewer.attach_recovery(app, &menu);
        viewer.attach_print(app, &menu);
        viewer.refresh_home_recent();
        if let Some(settings) = gtk::Settings::default() {
            let weak = Rc::downgrade(&viewer);
            settings.connect_gtk_recent_files_enabled_notify(move |_| {
                if let Some(viewer) = weak.upgrade() {
                    viewer.refresh_home_recent();
                }
            });
        }
        let help = gio::Menu::new();
        help.append(Some("설정…"), Some("win.preferences"));
        viewer.action(app, "preferences", &["<Primary>comma"], Self::show_settings);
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
        viewer.action(app, "show-toolbar", &["F6"], |ui| {
            ui.show_toolbar(true);
            let first = [&ui.previous, &ui.next, &ui.zoom_out, &ui.zoom_in]
                .into_iter()
                .find(|w| w.is_sensitive());
            if let Some(button) = first {
                button.grab_focus();
            }
        });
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
                    viewer.viewport_changed(false);
                }
            });
            let weak = Rc::downgrade(&viewer);
            let vertical = adjustment == viewer.scroller.vadjustment();
            adjustment.connect_value_changed(move |_| {
                if let Some(viewer) = weak.upgrade() {
                    viewer.viewport_changed(vertical);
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
        if self.file_request_blocked() {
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
        if self.file_request_blocked() {
            self.show_status("현재 문서 작업이 끝난 뒤 다시 시도해 주세요.");
            return;
        }
        if self.has_unsaved_edits() {
            self.confirm_transition(DocumentTransition::File(Box::new(work)));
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
        let next = {
            let state = self.state.borrow();
            if state.file_busy() || state.edit_busy() {
                return;
            }
            let Some(page) = state.page else { return };
            state
                .requested_page
                .saturating_add_signed(delta)
                .min(page.count() - 1)
        };
        self.with_fixed_scroll(|| {
            self.scroller
                .vadjustment()
                .set_value((self.canvas.page_top(next) - viewport::MARGIN).max(0.0))
        });
        self.show_status("");
        self.viewport_changed(false);
    }

    fn with_fixed_scroll(&self, act: impl FnOnce()) {
        let old = self.programmatic_scroll.replace(true);
        act();
        self.programmatic_scroll.set(old);
        self.scroll_anchor.set(self.scroller.vadjustment().value());
    }

    fn show_toolbar(&self, show: bool) {
        self.toolbar.set_visible(show);
        self.restore_toolbar.set_visible(!show);
        self.scroll_anchor.set(self.scroller.vadjustment().value());
    }

    fn viewport_changed(self: &Rc<Self>, moved: bool) {
        self.track_viewport(moved);
        self.queue_refresh();
    }

    fn track_viewport(&self, moved: bool) {
        let vertical = self.scroller.vadjustment();
        let y = vertical.value();
        if let Some(index) = self.canvas.update_visible(
            y,
            vertical.page_size(),
            (vertical.upper() - vertical.page_size()).max(0.),
        ) {
            let mut state = self.state.borrow_mut();
            let changed = state.requested_page != index;
            if changed {
                state.accessibility_page = None;
            }
            state.requested_page = index;
            if let (Some(page), Some(size)) = (state.page, self.canvas.measured(index)) {
                state.page = Some(page.at(index, size));
            }
            drop(state);
            if changed {
                self.reader.clear();
                if let Some(page) = self.state.borrow().page {
                    self.canvas.set_accessible_label(index, page.count(), "");
                }
                self.refresh_controls();
            }
            if moved && !self.programmatic_scroll.get() && self.preferences.get().auto_hide_toolbar
            {
                let anchor = self.scroll_anchor.get();
                if self.toolbar.is_visible() {
                    if y - anchor >= 32. {
                        self.show_toolbar(false);
                    } else {
                        self.scroll_anchor.set(anchor.min(y));
                    }
                } else if anchor - y >= 16. || y <= 0. {
                    self.show_toolbar(true);
                } else {
                    self.scroll_anchor.set(anchor.max(y));
                }
            }
        }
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

    fn attach_zoom_gestures(self: &Rc<Self>) {
        let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
        wheel.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(self);
        wheel.connect_scroll(move |c, _, dy| {
            if !c
                .current_event_state()
                .contains(gtk::gdk::ModifierType::CONTROL_MASK)
                || dy == 0.
            {
                return glib::Propagation::Proceed;
            }
            if let Some(ui) = weak.upgrade() {
                ui.change_zoom(if dy > 0. { -1 } else { 1 });
            }
            glib::Propagation::Stop
        });
        self.scroller.add_controller(wheel);
        let pinch = gtk::GestureZoom::new();
        let start = Rc::new(Cell::new(1.));
        let initial = start.clone();
        let weak = Rc::downgrade(self);
        pinch.connect_begin(move |_, _| {
            if let Some(ui) = weak.upgrade() {
                initial.set(ui.state.borrow().scale());
            }
        });
        let weak = Rc::downgrade(self);
        pinch.connect_scale_changed(move |gesture, factor| {
            if let Some(ui) = weak.upgrade() {
                let target = start.get() * factor * 100.;
                if let Some((index, _)) =
                    ZOOM_PERCENT.iter().enumerate().min_by(|(_, a), (_, b)| {
                        (f64::from(**a) - target)
                            .abs()
                            .total_cmp(&(f64::from(**b) - target).abs())
                    })
                {
                    ui.set_zoom_at(index, gesture.bounding_box_center());
                }
            }
        });
        self.scroller.add_controller(pinch);
    }

    fn set_zoom(self: &Rc<Self>, zoom: usize) {
        self.set_zoom_at(zoom, None);
    }

    fn set_zoom_at(self: &Rc<Self>, zoom: usize, center: Option<(f64, f64)>) {
        let h = self.scroller.hadjustment();
        let v = self.scroller.vadjustment();
        let (cx, cy) = center.unwrap_or((h.page_size() / 2., v.page_size() / 2.));
        let Some((index, anchor_x, anchor_y)) = self.canvas.anchor(h.value() + cx, v.value() + cy)
        else {
            return;
        };
        let (page, new_scale) = {
            let mut state = self.state.borrow_mut();
            if state.zoom == zoom || state.file_busy() {
                return;
            }
            let Some(page) = state.page else { return };
            state.zoom = zoom;
            (page, state.scale())
        };
        self.canvas.set_geometry(page, new_scale);
        let weak = Rc::downgrade(self);
        self.canvas.add_tick_callback(move |canvas, _| {
            let Some(ui) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            if ui.state.borrow().zoom != zoom {
                return glib::ControlFlow::Break;
            }
            let Some((width, height)) = canvas.content_extent() else {
                return glib::ControlFlow::Break;
            };
            // GTK reallocates the viewport after the zoom notification.
            if v.page_size() > 0. && (v.upper() - height.ceil().max(v.page_size())).abs() > 1. {
                return glib::ControlFlow::Continue;
            }
            let Some(size) = canvas.sheet_size(index) else {
                return glib::ControlFlow::Break;
            };
            let left = viewport::page_left(width.max(h.page_size()), size.width * new_scale);
            ui.with_fixed_scroll(|| {
                h.set_value(left + anchor_x * new_scale - cx);
                v.set_value(canvas.page_top(index) + anchor_y * new_scale - cy);
            });
            ui.viewport_changed(false);
            glib::ControlFlow::Break
        });
        self.refresh_controls();
        self.queue_refresh();
    }

    fn set_canvas_page(&self, page: Option<Page>) {
        self.reader.invalidate(page);
        if let Some(p) = page {
            self.canvas.set_geometry(p, self.state.borrow().scale());
        } else {
            self.canvas.clear();
        }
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
        self.with_fixed_scroll(|| {
            self.scroller.hadjustment().set_value(0.0);
            self.scroller.vadjustment().set_value(0.0);
        });
        self.show_toolbar(true);
    }

    fn refresh_controls(&self) {
        let state = self.state.borrow();
        let usable = !state.file_busy();
        if let Some(page) = state.page {
            let status = format!("{} / {}", state.requested_page + 1, page.count());
            if self.page_label.label() != status.as_str() {
                self.page_label.set_label(&status);
                self.restore_toolbar.set_label(&status);
                self.restore_toolbar
                    .update_property(&[gtk::accessible::Property::Label(&format!(
                        "현재 {}쪽, 전체 {}쪽. 도구 막대 표시",
                        state.requested_page + 1,
                        page.count()
                    ))]);
            }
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
                x: horizontal.value()
                    + viewport::page_left(horizontal.page_size(), page.size.width * zoom)
                    - viewport::page_left(f64::from(self.canvas.width()), page.size.width * zoom),
                y: vertical.value() - self.canvas.page_top(page.index) + viewport::MARGIN,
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
            let zoom = state.scale();
            let scale = self.canvas.visible_pages();
            let active = state.requested_page;
            // Cairo or Vulkan GSK cannot directly sample our desktop-GL texture on all supported GTK versions.
            let gl = !self.gpu_failed.get()
                && self.window.renderer().is_some_and(|r| {
                    r.type_()
                        .name()
                        .to_ascii_lowercase()
                        .ends_with("glrenderer")
                });
            let action = std::iter::once(active)
                .chain(scale.filter(|p| *p != active))
                .find_map(|index| {
                    if self.canvas.needs_size(index) {
                        return Some(Work::Page(index));
                    }
                    let sheet = page.at(index, self.canvas.measured(index)?);
                    let view = self.visible(sheet, zoom)?;
                    if let Some(caret) = state.editor.overlay.caret.filter(|c| c.page == index)
                        && std::mem::take(&mut state.needs_typing_band)
                        && self.canvas.has_frame(index)
                        && let Some(band) = view.caret_band(caret.x, caret.y, caret.height)
                    {
                        return Some(Work::TypingBand(sheet, band, gl));
                    }
                    self.canvas
                        .needs_frame(sheet, view)
                        .then_some(Work::Render(sheet, view, gl))
                });
            if let Some(work) = action {
                work
            } else if !state.editor.composing
                && page.index == active
                && state
                    .accessibility_page
                    .is_none_or(|loaded| !loaded.same_content(page))
            {
                state.accessibility_page = Some(page);
                Work::Accessibility(page)
            } else {
                return;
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
                    self.canvas.clear();
                    let mut state = self.state.borrow_mut();
                    state.accessibility_page = None;
                    state.keep_opened = true;
                    state.zoom = self.preferences.get().zoom();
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
                    self.gpu.take();
                    self.gpu_failed.set(false);
                    self.clear_recovery();
                    let mut state = self.state.borrow_mut();
                    state.page = None;
                    state.requested_page = 0;
                    state.zoom = self.preferences.get().zoom();
                    state.source = None;
                    state.needs_save_as = false;
                    state.editor = EditorView::default();
                    drop(state);
                    self.reset_ime();
                    self.find_panel.clear();
                    self.update_document_title();
                    self.refresh_home_recent();
                    self.empty.set_visible(true);
                    self.set_canvas_page(None);
                    self.reset_scroll();
                }
                result => self.show_status(&failure("문서를 닫을 수 없습니다.", result)),
            },
            Work::Page(index) => match reply {
                Ok(Reply::Page(page)) => {
                    let mut state = self.state.borrow_mut();
                    if state
                        .page
                        .is_some_and(|current| current.same_document_revision(page))
                    {
                        if state.requested_page == index {
                            state.page = Some(page);
                        }
                        let zoom = state.scale();
                        drop(state);
                        self.canvas.set_geometry(page, zoom);
                        self.viewport_changed(false);
                    }
                }
                result => {
                    self.canvas.failed_size(index);
                    self.show_status(&failure("쪽을 열 수 없습니다.", result));
                }
            },
            Work::Accessibility(page) => {
                let state = self.state.borrow();
                if state.page.is_some_and(|visible| visible.same_content(page))
                    && state.requested_page == page.index
                    && !state.editor.composing
                {
                    if let Ok(Reply::Accessibility(text)) = reply {
                        self.canvas
                            .set_accessible_page(Some(page), &text.description());
                        self.reader
                            .load(page, text, state.editor.selection.as_ref());
                    } else {
                        self.reader.unavailable(page);
                    }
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
            Work::Edit {
                edit: Edit::Accessible(source, _),
                ..
            } if self.state.borrow().requested_page != source.index => {}
            Work::Edit { edit, .. } => match reply {
                Ok(Reply::Edited(receipt)) => {
                    if let Edit::Accessible(_, selection) = &edit {
                        self.reader.acknowledged(selection);
                    }
                    let typing = matches!(edit, Edit::Insert(_) | Edit::Preedit(_));
                    let follow_caret = !matches!(edit, Edit::FinishComposition { .. });
                    self.update_edit_receipt(receipt, typing, follow_caret);
                }
                result => {
                    if let Edit::Accessible(_, selection) = &edit {
                        self.reader.acknowledged(selection);
                        self.reader
                            .update(self.state.borrow().editor.selection.as_ref(), true);
                    }
                    self.show_status(&failure("편집할 수 없습니다.", result));
                }
            },
            Work::Save { path, then, .. } => match reply {
                Ok(Reply::Edited(receipt)) => {
                    let saved = receipt.save_completed();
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
                        if let Some(transition) = then {
                            self.complete_transition(transition);
                        }
                    }
                }
                result => self.show_status(&failure("저장할 수 없습니다.", result)),
            },
            Work::TypingBand(page, band, _) => {
                let state = self.state.borrow();
                if self.canvas.visible_pages().contains(&page.index)
                    && state
                        .page
                        .is_some_and(|current| current.same_document_revision(page))
                    && let Some(caret) = state.editor.overlay.caret
                    && self
                        .visible(page, state.scale())
                        .and_then(|view| view.caret_band(caret.x, caret.y, caret.height))
                        == Some(band)
                {
                    drop(state);
                    self.paint(page, band, true, reply);
                }
            }
            Work::Render(page, view, _) => {
                let state = self.state.borrow();
                if self.canvas.visible_pages().contains(&page.index)
                    && state
                        .page
                        .is_some_and(|current| current.same_document_revision(page))
                    && state.scale() == view.zoom
                {
                    drop(state);
                    self.paint(page, view, false, reply);
                }
            }
        }
        self.refresh_controls();
        self.queue_refresh();
    }

    fn paint(&self, page: Page, view: Viewport, band: bool, reply: Result<Reply>) {
        let result = match reply {
            Ok(Reply::Scene(scene)) => {
                let mut renderer = self.gpu.borrow_mut();
                let result = (|| {
                    if renderer.is_none() {
                        *renderer = Some(gl_renderer::GlRenderer::new(
                            self.canvas.upcast_ref(),
                            scene.snapshot.api,
                        )?);
                    }
                    renderer.as_ref().unwrap().render(&scene, view)
                })();
                match result {
                    Ok(texture) => {
                        let (x, y, _, _) = view.pixel_bounds();
                        self.canvas.set_texture(page, texture, x, y, view, band);
                        self.update_ime_location();
                        return;
                    }
                    Err(e) => {
                        drop(renderer);
                        self.disable_gpu(&format!("{e:#}"));
                        return;
                    }
                }
            }
            Ok(Reply::Frame(frame)) => {
                self.canvas.set_frame(page, frame, view, band);
                self.update_ime_location();
                return;
            }
            Ok(Reply::GraphicsFailed(reason)) => {
                self.disable_gpu(&reason);
                return;
            }
            other => other,
        };
        if !band {
            self.canvas.mark_attempt(page, view);
            self.show_status(&failure("문서를 그릴 수 없습니다.", result));
        }
    }

    fn disable_gpu(&self, reason: &str) {
        glib::g_debug!("rhwp", "Native OpenGL fallback: {reason}");
        self.gpu.take();
        self.gpu_failed.set(true);
    }

    fn adopt_opened_page(&self, page: Page, path: PathBuf, needs_save_as: bool) {
        self.clear_recovery();
        self.canvas.clear();
        let mut state = self.state.borrow_mut();
        state.accessibility_page = None;
        // Promote only a still-current open before requesting its pages.
        state.keep_opened = true;
        state.zoom = self.preferences.get().zoom();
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
    let mut args = std::env::args_os().skip(1);
    let headless = match args.next().as_deref().and_then(std::ffi::OsStr::to_str) {
        Some("--thumbnail") => Some(thumbnail::write(args)),
        Some("--preview-pages") => Some(preview::serve(args)),
        _ => None,
    };
    if let Some(result) = headless {
        return match result {
            Ok(()) => glib::ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("RHWP: {error:#}");
                glib::ExitCode::FAILURE
            }
        };
    }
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
