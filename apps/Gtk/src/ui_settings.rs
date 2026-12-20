use super::{DEFAULT_ZOOM, Viewer, ZOOM_PERCENT};
use anyhow::Result;
use gtk::{glib, prelude::*};
use serde::{Deserialize, Serialize};
use std::{
    fs::{DirBuilder, File},
    io,
    os::unix::fs::DirBuilderExt,
    path::Path,
    rc::Rc,
};

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct Preferences {
    theme: Theme,
    opening_zoom: u32,
    pub auto_hide_toolbar: bool,
    pub remember_recent: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            opening_zoom: 100,
            auto_hide_toolbar: true,
            remember_recent: true,
        }
    }
}
impl Preferences {
    pub fn load() -> Self {
        let path = glib::user_config_dir().join("rhwp-gtk/settings.json");
        match File::open(&path) {
            Ok(f) => serde_json::from_reader(f).unwrap_or_else(|e| {
                eprintln!("설정을 읽을 수 없습니다. {e}");
                Self::default()
            }),
            Err(e) => {
                if e.kind() != io::ErrorKind::NotFound {
                    eprintln!("설정을 열 수 없습니다. {e}");
                }
                Self::default()
            }
        }
    }
    fn save(self, directory: &Path) -> Result<()> {
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(directory)?;
        let mut tmp = tempfile::NamedTempFile::new_in(directory)?;
        serde_json::to_writer(tmp.as_file_mut(), &self)?;
        tmp.persist(directory.join("settings.json"))?;
        Ok(())
    }
    pub fn apply_theme(self) {
        if let Some(gtk) = gtk::Settings::default() {
            match self.theme {
                Theme::System => gtk.reset_property("gtk-application-prefer-dark-theme"),
                Theme::Light => gtk.set_gtk_application_prefer_dark_theme(false),
                Theme::Dark => gtk.set_gtk_application_prefer_dark_theme(true),
            }
        }
    }
    pub fn zoom(self) -> usize {
        ZOOM_PERCENT
            .iter()
            .position(|&n| n == self.opening_zoom)
            .unwrap_or(DEFAULT_ZOOM)
    }
}

impl Viewer {
    pub(super) fn show_settings(self: &Rc<Self>) {
        let previous = self.preferences.get();
        let dialog = gtk::Dialog::builder()
            .title("설정")
            .transient_for(&self.window)
            .modal(true)
            .build();
        dialog.add_button("취소", gtk::ResponseType::Cancel);
        dialog.add_button("적용", gtk::ResponseType::Apply);
        let form = gtk::Grid::builder()
            .column_spacing(20)
            .row_spacing(12)
            .margin_top(16)
            .margin_bottom(16)
            .margin_start(18)
            .margin_end(18)
            .build();
        dialog.content_area().append(&form);
        let theme = gtk::DropDown::from_strings(&["시스템 설정", "밝게", "어둡게"]);
        theme.set_selected(match previous.theme {
            Theme::System => 0,
            Theme::Light => 1,
            Theme::Dark => 2,
        });
        let names: Vec<_> = ZOOM_PERCENT.iter().map(|n| format!("{n}%")).collect();
        let zoom =
            gtk::DropDown::from_strings(&names.iter().map(String::as_str).collect::<Vec<_>>());
        zoom.set_selected(previous.zoom() as u32);
        for (row, text, field) in [(0, "앱 테마", &theme), (1, "문서를 열 때 배율", &zoom)]
        {
            let label = gtk::Label::builder().label(text).xalign(0.).build();
            field.update_property(&[gtk::accessible::Property::Label(text)]);
            form.attach(&label, 0, row, 1, 1);
            form.attach(field, 1, row, 1, 1);
        }
        let hide = gtk::CheckButton::with_label("스크롤할 때 도구 막대 자동 숨기기");
        hide.set_active(previous.auto_hide_toolbar);
        form.attach(&hide, 0, 2, 2, 1);
        let recent = gtk::CheckButton::with_label("최근 문서 기록 및 표시");
        recent.set_active(previous.remember_recent);
        form.attach(&recent, 0, 3, 2, 1);
        let backend = self
            .gpu
            .borrow()
            .as_ref()
            .map(|gl| {
                let software = if gl.software {
                    " (소프트웨어)"
                } else {
                    ""
                };
                format!("Skia OpenGL · {}{software}", gl.device)
            })
            .unwrap_or_else(|| {
                if self.canvas.has_frame(self.state.borrow().requested_page) {
                    "Skia CPU".into()
                } else {
                    "문서를 열면 표시됩니다.".into()
                }
            });
        let renderer = gtk::Label::builder()
            .label(format!("문서 렌더러 · {backend}"))
            .wrap(true)
            .xalign(0.)
            .build();
        form.attach(&renderer, 0, 4, 2, 1);
        let weak = Rc::downgrade(self);
        dialog.connect_response(move |d, action| {
            if action == gtk::ResponseType::Apply
                && let Some(viewer) = weak.upgrade()
            {
                let prefs = Preferences {
                    theme: match theme.selected() {
                        1 => Theme::Light,
                        2 => Theme::Dark,
                        _ => Theme::System,
                    },
                    opening_zoom: ZOOM_PERCENT[zoom.selected() as usize],
                    auto_hide_toolbar: hide.is_active(),
                    remember_recent: recent.is_active(),
                };
                if let Err(e) = prefs.save(&glib::user_config_dir().join("rhwp-gtk")) {
                    viewer.show_status(&format!("설정을 저장할 수 없습니다. {e:#}"));
                    d.close();
                    return;
                }
                viewer.preferences.set(prefs);
                prefs.apply_theme();
                if !prefs.auto_hide_toolbar {
                    viewer.show_toolbar(true);
                }
                viewer.refresh_home_recent();
            }
            d.close();
        });
        dialog.present();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_and_obsolete_preferences_preserve_supported_defaults() {
        let p: Preferences =
            serde_json::from_str(r#"{"openingZoom":771,"unrecognized":true}"#).unwrap();
        assert_eq!(p.zoom(), DEFAULT_ZOOM);
        assert!(p.auto_hide_toolbar && p.remember_recent);
        let d = tempfile::tempdir().unwrap();
        p.save(d.path()).unwrap();
        let saved: Preferences =
            serde_json::from_reader(File::open(d.path().join("settings.json")).unwrap()).unwrap();
        assert_eq!(saved.zoom(), DEFAULT_ZOOM);
    }
}
