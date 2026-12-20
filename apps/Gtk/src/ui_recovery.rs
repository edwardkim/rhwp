use super::{Viewer, Work};
use crate::native::RecoveryFile;
use gtk::{gio, glib, prelude::*};
use std::rc::Rc;
use std::time::UNIX_EPOCH;

impl Viewer {
    pub(super) fn attach_recovery(self: &Rc<Self>, app: &gtk::Application, menu: &gio::Menu) {
        self.action(
            app,
            "open-recovery",
            &["<Primary><Shift>r"],
            Self::choose_recovery,
        );
        menu.append(Some("복구 문서 열기…"), Some("win.open-recovery"));

        let weak = Rc::downgrade(self);
        glib::timeout_add_seconds_local(15, move || {
            let Some(viewer) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let should_capture = {
                let state = viewer.state.borrow();
                state.editor.dirty
                    && !state.editor.composing
                    && !state.file_busy()
                    && !state.edit_busy()
                    && state.page.is_some_and(|current| {
                        state
                            .recovery_page
                            .is_none_or(|saved| !saved.same_content(current))
                    })
            };
            if should_capture {
                viewer.state.borrow_mut().capture_recovery = true;
                viewer.queue_refresh();
            }
            glib::ControlFlow::Continue
        });
    }

    fn choose_recovery(self: &Rc<Self>) {
        self.show_recovery_choices(true);
    }

    pub(super) fn prompt_startup_recovery(self: &Rc<Self>) {
        if !self.startup_recovery_checked.replace(true) && self.state.borrow().page.is_none() {
            self.show_recovery_choices(false);
        }
    }

    fn show_recovery_choices(self: &Rc<Self>, notify_empty: bool) {
        if self.state.borrow().file_busy() {
            return;
        }
        let files = match RecoveryFile::candidates() {
            Ok(files) if files.is_empty() => {
                if notify_empty {
                    self.show_status("열 수 있는 복구 문서가 없습니다.");
                }
                return;
            }
            Ok(files) => files,
            Err(error) => {
                self.show_status(&format!("복구 문서를 확인할 수 없습니다. {error:#}"));
                return;
            }
        };
        let dialog = gtk::Dialog::builder()
            .title("복구 문서 열기")
            .modal(true)
            .transient_for(&self.window)
            .build();
        dialog.add_button("취소", gtk::ResponseType::Cancel);
        dialog.add_button("삭제", gtk::ResponseType::Reject);
        dialog.add_button("복구", gtk::ResponseType::Accept);
        dialog.set_default_response(gtk::ResponseType::Accept);
        let titles: Vec<String> = files
            .iter()
            .map(|file| {
                let date = file
                    .modified()
                    .duration_since(UNIX_EPOCH)
                    .ok()
                    .and_then(|elapsed| {
                        glib::DateTime::from_unix_local(elapsed.as_secs() as i64).ok()
                    })
                    .and_then(|date| date.format("%Y-%m-%d %H:%M").ok());
                date.map_or_else(
                    || file.display_name().to_owned(),
                    |date| format!("{} · {date}", file.display_name()),
                )
            })
            .collect();
        let choices: Vec<&str> = titles.iter().map(String::as_str).collect();
        let picker = gtk::DropDown::from_strings(&choices);
        let content = dialog.content_area();
        content.set_spacing(8);
        content.set_margin_start(16);
        content.set_margin_end(16);
        content.set_margin_top(12);
        content.set_margin_bottom(12);
        content.append(&gtk::Label::new(Some(
            "열거나 삭제할 자동 복구 사본을 선택하세요.",
        )));
        content.append(&picker);

        let weak = Rc::downgrade(self);
        dialog.connect_response(move |dialog, response| {
            dialog.close();
            let Some(ui) = weak.upgrade() else { return };
            let Some(file) = files.get(picker.selected() as usize) else {
                return;
            };
            match response {
                gtk::ResponseType::Accept => ui.file_action(Work::OpenRecovery(file.clone())),
                gtk::ResponseType::Reject => {
                    if let Err(error) = file.discard() {
                        ui.show_status(&format!("복구 사본을 삭제할 수 없습니다. {error:#}"));
                    }
                }
                _ => {}
            }
        });
        dialog.present();
    }

    pub(super) fn clear_recovery(&self) {
        let file = {
            let mut state = self.state.borrow_mut();
            state.capture_recovery = false;
            state.recovery_page = None;
            state.recovery_file.take()
        };
        if let Some(file) = file
            && let Err(error) = file.discard()
        {
            self.show_status(&format!("자동 복구 사본을 지울 수 없습니다. {error:#}"));
        }
    }
}
