use super::Viewer;
use crate::ui_features::Feature;
use gtk::{gio, prelude::*};
use std::path::PathBuf;
use std::rc::Rc;

pub struct PrintJob {
    job: gtk::PrintJob,
    directory: tempfile::TempDir,
}

impl Viewer {
    pub(super) fn attach_print(self: &Rc<Self>, app: &gtk::Application, menu: &gio::Menu) {
        self.action(app, "print", &["<Primary>p"], Self::choose_printer);
        menu.append(Some("인쇄…"), Some("win.print"));
    }

    fn choose_printer(self: &Rc<Self>) {
        if !self.can_queue_feature() || self.print_job.borrow().is_some() {
            return;
        }
        let Some(page) = self.state.borrow().page else {
            return;
        };
        let dialog = gtk::PrintUnixDialog::new(Some("문서 인쇄"), Some(&self.window));
        dialog.set_modal(true);
        dialog.set_manual_capabilities(gtk::PrintCapabilities::GENERATE_PDF);
        dialog.set_current_page(page.index as i32);
        let weak = Rc::downgrade(self);
        dialog.connect_response(move |dialog, response| {
            if response == gtk::ResponseType::Ok
                && let Some(ui) = weak.upgrade()
            {
                if ui
                    .state
                    .borrow()
                    .page
                    .is_some_and(|current| current.same_content(page))
                {
                    ui.prepare_print(dialog);
                } else {
                    ui.show_status("문서가 바뀌었습니다. 인쇄를 다시 선택해 주세요.");
                }
            }
            dialog.close();
        });
        dialog.present();
    }

    fn prepare_print(self: &Rc<Self>, dialog: &gtk::PrintUnixDialog) {
        if !self.can_queue_feature() {
            self.show_status("다른 문서 작업이 끝난 뒤 인쇄를 다시 선택해 주세요.");
            return;
        }
        let Some(printer) = dialog.selected_printer() else {
            self.show_status("인쇄할 프린터를 선택해 주세요.");
            return;
        };
        let settings = dialog.settings();
        let whole_document = match settings.print_pages() {
            gtk::PrintPages::All => true,
            gtk::PrintPages::Current => false,
            _ => {
                self.show_status("인쇄 범위에서 전체 쪽이나 현재 쪽을 선택해 주세요.");
                return;
            }
        };
        settings.set_print_pages(gtk::PrintPages::All);
        let directory = match tempfile::Builder::new().prefix("rhwp-print-").tempdir() {
            Ok(directory) => directory,
            Err(error) => {
                self.show_status(&format!("인쇄용 임시 폴더를 만들 수 없습니다. {error}"));
                return;
            }
        };
        let path = directory.path().join("document.pdf");
        let job = gtk::PrintJob::new("RHWP", &printer, &settings, &dialog.page_setup());
        self.print_job.replace(Some(PrintJob { job, directory }));
        self.show_status("인쇄할 문서를 준비하는 중…");
        self.queue_feature(Feature::Print {
            path,
            whole_document,
        });
    }

    pub(super) fn send_print(self: &Rc<Self>, path: PathBuf) {
        let Some(PrintJob { job, directory }) = self.print_job.take() else {
            return;
        };
        if let Err(error) = job.set_source_file(path) {
            self.show_status(&format!("인쇄할 문서를 열 수 없습니다. {error}"));
            return;
        }
        let hold = self.window.application().map(|app| app.hold());
        let weak = Rc::downgrade(self);
        job.send(move |_, result| {
            // Keep the private PDF and application alive until GTK reports submission.
            let _ = (&directory, &hold);
            if let Some(ui) = weak.upgrade() {
                match result {
                    Ok(()) => ui.show_status("인쇄 작업을 프린터에 보냈습니다."),
                    Err(error) => ui.show_status(&format!("인쇄 작업을 보낼 수 없습니다. {error}")),
                }
            }
        });
    }
}
