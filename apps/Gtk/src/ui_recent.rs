use super::{Viewer, Work};
use anyhow::Result;
use gtk::{gio, prelude::*};
use std::fs::{DirBuilder, File, OpenOptions};
use std::io::ErrorKind;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::PathBuf;
use std::rc::Rc;

const RECENT_LIMIT: usize = 10;

pub(super) struct RecentDocuments(pub(super) PathBuf);

impl RecentDocuments {
    fn uris(&self) -> Result<Vec<String>> {
        match File::open(self.0.join("recent-documents.json")) {
            Ok(input) => Ok(serde_json::from_reader(input)?),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error.into()),
        }
    }

    fn files(&self) -> Result<Vec<gio::File>> {
        Ok(self
            .uris()?
            .into_iter()
            .map(|uri| gio::File::for_uri(&uri))
            .filter(|file| file.is_native())
            .take(RECENT_LIMIT)
            .collect())
    }

    fn update(&self, file: &gio::File, remember: bool) -> Result<()> {
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&self.0)?;
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(self.0.join("recent-documents.lock"))?;
        lock.lock()?;
        let uri = file.uri();
        let mut entries = self.uris()?;
        entries.retain(|entry| entry != uri.as_str());
        if remember {
            entries.insert(0, uri.to_string());
        }
        entries.truncate(RECENT_LIMIT);
        let mut tmp = tempfile::NamedTempFile::new_in(&self.0)?;
        serde_json::to_writer(tmp.as_file_mut(), &entries)?;
        tmp.persist(self.0.join("recent-documents.json"))?;
        Ok(())
    }
}

impl Viewer {
    pub(super) fn remember_current_document(&self) {
        let state = self.state.borrow();
        if !state.needs_save_as
            && self.recent_enabled()
            && let Some(path) = &state.source
            && let Err(error) = self.recent.update(&gio::File::for_path(path), true)
        {
            eprintln!("최근 문서에 추가할 수 없습니다. {error:#}");
        }
    }

    fn recent_enabled(&self) -> bool {
        self.preferences.get().remember_recent
            && gtk::Settings::default()
                .is_some_and(|settings| settings.is_gtk_recent_files_enabled())
    }

    pub(super) fn refresh_home_recent(self: &Rc<Self>) {
        while let Some(child) = self.home_recent.first_child() {
            self.home_recent.remove(&child);
        }
        if !self.recent_enabled() {
            return;
        }
        let Ok(files) = self.recent.files() else {
            return;
        };
        for (i, file) in files.into_iter().take(5).enumerate() {
            let Some(path) = file.path() else { continue };
            if i == 0 {
                self.home_recent.append(&gtk::Label::new(Some("최근 문서")));
            }
            let label = path.file_name().unwrap_or_default().to_string_lossy();
            let title = gtk::Label::builder()
                .label(label.as_ref())
                .ellipsize(gtk::pango::EllipsizeMode::Middle)
                .max_width_chars(40)
                .build();
            let button = gtk::Button::builder()
                .child(&title)
                .tooltip_text(file.parse_name())
                .build();
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                if let Some(viewer) = weak.upgrade() {
                    viewer.file_action(Work::Open(path.clone()));
                }
            });
            self.home_recent.append(&button);
        }
    }

    pub(super) fn choose_recent(self: &Rc<Self>) {
        if !self.recent_enabled() {
            self.show_status(
                "최근 문서 기록이 꺼져 있습니다. 앱 및 시스템 설정에서 변경할 수 있습니다.",
            );
            return;
        }
        let files = match self.recent.files() {
            Ok(files) => files,
            Err(error) => {
                self.show_status(&format!("최근 문서를 확인할 수 없습니다. {error:#}"));
                return;
            }
        };
        if files.is_empty() {
            self.show_status("최근에 열거나 저장한 문서가 없습니다.");
            return;
        }

        let dialog = gtk::Dialog::builder()
            .title("최근 문서")
            .transient_for(&self.window)
            .modal(true)
            .build();
        dialog.add_button("취소", gtk::ResponseType::Cancel);
        dialog.add_button("목록에서 제거", gtk::ResponseType::Reject);
        dialog.add_button("열기", gtk::ResponseType::Accept);
        dialog.set_default_response(gtk::ResponseType::Accept);
        let titles: Vec<_> = files.iter().map(|file| file.parse_name()).collect();
        let labels: Vec<&str> = titles.iter().map(|title| title.as_str()).collect();
        let picker = gtk::DropDown::from_strings(&labels);
        picker.set_enable_search(true);
        picker.update_property(&[gtk::accessible::Property::Label("최근 문서 경로")]);
        let content = dialog.content_area();
        content.set_margin_top(12);
        content.set_margin_bottom(12);
        content.set_margin_start(16);
        content.set_margin_end(16);
        content.append(&picker);

        let weak = Rc::downgrade(self);
        dialog.connect_response(move |dialog, action| {
            dialog.close();
            let Some(ui) = weak.upgrade() else { return };
            let Some(file) = files.get(picker.selected() as usize) else {
                return;
            };
            match action {
                gtk::ResponseType::Accept => {
                    if let Some(path) = file.path() {
                        ui.file_action(Work::Open(path));
                    }
                }
                gtk::ResponseType::Reject => match ui.recent.update(file, false) {
                    Ok(()) => {
                        ui.refresh_home_recent();
                        ui.show_status("최근 문서 목록에서 제거했습니다.");
                    }
                    Err(error) => {
                        ui.show_status(&format!("목록에서 제거할 수 없습니다. {error:#}"))
                    }
                },
                _ => {}
            }
        });
        dialog.present();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStringExt;

    #[test]
    fn recent_order_survives_restart_and_removing_one_path_preserves_its_file() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let history = dir.path().join("state");
        let recent = RecentDocuments(history.clone());
        assert!(recent.files()?.is_empty());
        let first = dir.path().join("쪽 1.hwp");
        let second = dir.path().join("other/쪽 1.hwp");
        let unusual = dir.path().join(std::ffi::OsString::from_vec(vec![
            0xff, b'.', b'h', b'w', b'p',
        ]));
        std::fs::write(&first, b"first")?;
        for path in [&first, &second, &unusual, &first] {
            recent.update(&gio::File::for_path(path), true)?;
        }
        let paths = |list: &RecentDocuments| -> Result<Vec<PathBuf>> {
            Ok(list
                .files()?
                .into_iter()
                .map(|file| file.path().unwrap())
                .collect())
        };
        let restored = RecentDocuments(history);
        assert_eq!(
            paths(&restored)?,
            [first.clone(), unusual.clone(), second.clone()]
        );
        restored.update(&gio::File::for_path(&first), false)?;
        assert_eq!(paths(&recent)?, [unusual, second]);
        assert_eq!(std::fs::read(first)?, b"first");
        Ok(())
    }

    #[test]
    fn only_the_ten_most_recent_files_are_kept() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let recent = RecentDocuments(dir.path().into());
        for n in 0..12 {
            recent.update(
                &gio::File::for_path(dir.path().join(format!("{n}.hwpx"))),
                true,
            )?;
        }
        let names: Vec<_> = recent
            .files()?
            .into_iter()
            .map(|file| file.basename().unwrap())
            .collect();
        let expected: Vec<_> = (2..12)
            .rev()
            .map(|n| PathBuf::from(format!("{n}.hwpx")))
            .collect();
        assert_eq!(names, expected);
        Ok(())
    }
}
