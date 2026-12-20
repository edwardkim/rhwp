use super::Viewer;
use crate::native::{Edit, Page, Selection};
use gtk::glib::{Unichar, UnicodeType};
use gtk::prelude::*;
use serde::Deserialize;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct SymbolGroup {
    group: String,
    characters: String,
}

#[derive(Deserialize)]
struct EquationGroup {
    group: String,
    templates: Vec<Template>,
}

#[derive(Deserialize)]
struct Template {
    label: String,
    script: String,
}

#[derive(Deserialize)]
struct Catalog {
    symbols: Vec<SymbolGroup>,
    equations: Vec<EquationGroup>,
}

static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../Shared/insert-palette.json"))
        .expect("valid shared insert palette")
});

#[derive(Clone, Copy)]
enum Kind {
    Symbol,
    Equation,
}

struct Choice {
    label: String,
    value: String,
}

fn direct_symbol(query: &str) -> Option<char> {
    let mut literal = query.chars();
    let first = literal.next()?;
    if literal.next().is_none() {
        return printable(first).then_some(first);
    }
    let lower = query.to_ascii_lowercase();
    let hex = match lower
        .strip_prefix("u+")
        .or_else(|| lower.strip_prefix("0x"))
    {
        Some(digits) if (1..=6).contains(&digits.len()) => digits,
        None if (4..=6).contains(&lower.len()) => &lower,
        _ => return None,
    };
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let c = char::from_u32(u32::from_str_radix(hex, 16).ok()?)?;
    printable(c).then_some(c)
}

fn printable(c: char) -> bool {
    !matches!(
        c.unicode_type(),
        UnicodeType::Control
            | UnicodeType::Format
            | UnicodeType::Unassigned
            | UnicodeType::Surrogate
            | UnicodeType::LineSeparator
            | UnicodeType::ParagraphSeparator
    )
}

fn symbol_choice(c: char) -> Choice {
    let glyph = match c.unicode_type() {
        UnicodeType::SpacingMark | UnicodeType::EnclosingMark | UnicodeType::NonSpacingMark => {
            format!("◌{c}")
        }
        UnicodeType::SpaceSeparator => "공백".into(),
        _ => c.to_string(),
    };
    Choice {
        label: format!("{glyph}  U+{:04X}", u32::from(c)),
        value: c.to_string(),
    }
}

impl Kind {
    fn groups(self) -> Vec<&'static str> {
        match self {
            Self::Symbol => CATALOG.symbols.iter().map(|g| g.group.as_str()).collect(),
            Self::Equation => CATALOG.equations.iter().map(|g| g.group.as_str()).collect(),
        }
    }

    fn choices(self, group: usize, query: &str) -> Vec<Choice> {
        match self {
            Self::Symbol if !query.is_empty() => direct_symbol(query)
                .into_iter()
                .map(symbol_choice)
                .collect(),
            Self::Symbol => CATALOG.symbols[group]
                .characters
                .chars()
                .map(symbol_choice)
                .collect(),
            Self::Equation => {
                let q = query.trim().to_lowercase();
                let code = (!q.is_empty()).then(|| direct_symbol(&q)).flatten();
                let mut results = Vec::new();
                for (idx, section) in CATALOG.equations.iter().enumerate() {
                    if q.is_empty() && idx != group {
                        continue;
                    }
                    for item in &section.templates {
                        if q.is_empty()
                            || item.label.to_lowercase().contains(&q)
                            || item.script.to_lowercase().contains(&q)
                            || code.is_some_and(|c| item.label.contains(c))
                        {
                            results.push(Choice {
                                label: format!("{}  {}", item.label, item.script),
                                value: item.script.clone(),
                            });
                        }
                    }
                }
                results
            }
        }
    }
}

fn present_picker(dialog: gtk::Dialog, kind: Kind, choose: impl Fn(&str) + 'static) {
    let (search_name, placeholder, category, results_name) = match kind {
        Kind::Symbol => (
            "문자 검색",
            "문자 또는 U+ 코드",
            "문자 분류",
            "문자 검색 결과",
        ),
        Kind::Equation => (
            "수식 서식 검색",
            "이름, 명령 또는 U+ 코드",
            "수식 분류",
            "수식 서식 검색 결과",
        ),
    };
    let search = gtk::Entry::builder().placeholder_text(placeholder).build();
    search.update_property(&[gtk::accessible::Property::Label(search_name)]);
    let groups = gtk::DropDown::from_strings(&kind.groups());
    groups.update_property(&[gtk::accessible::Property::Label(category)]);
    let model = gtk::StringList::new(&[]);
    let selection = gtk::SingleSelection::new(Some(model.clone()));
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        let label = gtk::Label::builder()
            .xalign(0.0)
            .margin_top(4)
            .margin_bottom(4)
            .build();
        item.downcast_ref::<gtk::ListItem>()
            .unwrap()
            .set_child(Some(&label));
    });
    factory.connect_bind(|_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().unwrap();
        let text = item.item().and_downcast::<gtk::StringObject>().unwrap();
        item.child()
            .and_downcast::<gtk::Label>()
            .unwrap()
            .set_label(&text.string());
    });
    let list = gtk::ListView::new(Some(selection.clone()), Some(factory));
    list.update_property(&[gtk::accessible::Property::Label(results_name)]);
    let scroll = gtk::ScrolledWindow::builder()
        .min_content_width(330)
        .min_content_height(200)
        .vexpand(true)
        .child(&list)
        .build();
    let empty = gtk::Label::new(Some("검색 결과가 없습니다."));
    let area = dialog.content_area();
    area.append(&search);
    area.append(&groups);
    area.append(&scroll);
    area.append(&empty);
    let choices = Rc::new(RefCell::new(Vec::<Choice>::new()));
    let refresh = {
        let choices = choices.clone();
        let selection = selection.clone();
        let weak = dialog.downgrade();
        Rc::new(move |group: u32, query: &str| {
            let rows = kind.choices(group as usize, query);
            let labels: Vec<_> = rows.iter().map(|r| r.label.as_str()).collect();
            model.splice(0, model.n_items(), &labels);
            selection.set_selected(0);
            empty.set_visible(rows.is_empty());
            if let Some(dialog) = weak.upgrade() {
                dialog.set_response_sensitive(gtk::ResponseType::Accept, !rows.is_empty());
            }
            choices.replace(rows);
        })
    };
    refresh(groups.selected(), "");
    let group_ref = groups.downgrade();
    let search_ref = search.downgrade();
    let changed = refresh.clone();
    search.connect_changed(move |entry| {
        if let Some(groups) = group_ref.upgrade() {
            changed(groups.selected(), &entry.text());
        }
    });
    groups.connect_selected_notify(move |groups| {
        if let Some(entry) = search_ref.upgrade() {
            if entry.text().is_empty() {
                refresh(groups.selected(), "");
            } else {
                entry.set_text("");
            }
        }
    });
    let weak = dialog.downgrade();
    let activated = selection.clone();
    list.connect_activate(move |_, position| {
        if let Some(dialog) = weak.upgrade() {
            activated.set_selected(position);
            dialog.response(gtk::ResponseType::Accept);
        }
    });
    dialog.connect_response(move |dialog, response| {
        if response == gtk::ResponseType::Accept
            && let Some(row) = choices.borrow().get(selection.selected() as usize)
        {
            choose(&row.value);
        }
        dialog.close();
    });
    search.set_activates_default(true);
    gtk::prelude::GtkWindowExt::set_focus(&dialog, Some(&search));
    dialog.present();
}

impl Viewer {
    pub(crate) fn insertion_target(&self) -> Option<(Page, Selection)> {
        let state = self.state.borrow();
        if state.file_busy() || !state.editor.has_selection || self.reader.has_focus() {
            return None;
        }
        Some((state.page?, state.editor.selection.clone()?))
    }

    pub(crate) fn insert_target_matches(&self, (page, selection): &(Page, Selection)) -> bool {
        self.insertion_target()
            .is_some_and(|(current, caret)| current.same_content(*page) && caret == *selection)
    }

    pub(super) fn choose_symbol(self: &Rc<Self>) {
        let Some(target) = self.insertion_target() else {
            return;
        };
        let dialog = self.input_dialog("문자표", "삽입");
        let weak = Rc::downgrade(self);
        present_picker(dialog, Kind::Symbol, move |text| {
            if let Some(ui) = weak.upgrade()
                && ui.insert_target_matches(&target)
            {
                ui.queue_edit(Edit::Paste {
                    target: target.clone(),
                    text: text.into(),
                });
            }
        });
    }

    pub(super) fn add_template_button(
        self: &Rc<Self>,
        parent: &gtk::Dialog,
        editor: &gtk::TextView,
    ) {
        let button = gtk::Button::with_label("수식 서식…");
        parent.content_area().append(&button);
        let parent = parent.downgrade();
        let editor = editor.downgrade();
        let weak = Rc::downgrade(self);
        button.connect_clicked(move |_| {
            let (Some(ui), Some(parent), Some(editor)) =
                (weak.upgrade(), parent.upgrade(), editor.upgrade())
            else {
                return;
            };
            let buffer = editor.buffer();
            let (start, end) = buffer
                .selection_bounds()
                .map(|(a, b)| (a.offset(), b.offset()))
                .unwrap_or_else(|| (buffer.cursor_position(), buffer.cursor_position()));
            let dialog = ui.input_dialog("수식 서식", "선택");
            dialog.set_transient_for(Some(&parent));
            present_picker(dialog, Kind::Equation, move |template| {
                let mut at = buffer.iter_at_offset(start);
                buffer.begin_user_action();
                if start != end {
                    buffer.delete(&mut at, &mut buffer.iter_at_offset(end));
                }
                buffer.insert(&mut at, template);
                let slot = template
                    .split_once("{}")
                    .map(|(before, _)| before.chars().count() + 1)
                    .unwrap_or(template.chars().count());
                buffer.place_cursor(&buffer.iter_at_offset(start + slot as i32));
                buffer.end_user_action();
                editor.grab_focus();
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_queries_accept_printable_scalars_and_reject_invisible_input() {
        for query in ["★", "U+2605", "0X2605", "2605", "u+1f600", "😀"] {
            let choice = Kind::Symbol.choices(0, query);
            assert_eq!(choice.len(), 1);
            assert_eq!(
                choice[0].value,
                if matches!(query, "u+1f600" | "😀") {
                    "😀"
                } else {
                    "★"
                }
            );
        }
        for invalid in [
            "110000",
            "D800",
            "U+0000",
            "0x0A",
            "U+200B",
            "2028",
            "U+0378",
            "U+1234567",
            "0x",
            "toolong",
        ] {
            assert!(Kind::Symbol.choices(0, invalid).is_empty(), "{invalid}");
        }
        assert_eq!(symbol_choice(' ').label, "공백  U+0020");
        assert_eq!(
            Kind::Symbol.choices(0, "U+0301")[0].label,
            "◌\u{301}  U+0301"
        );
    }

    #[test]
    fn search_spans_equation_groups_and_preserves_script_case() {
        assert!(
            Kind::Equation
                .choices(0, "")
                .iter()
                .any(|c| c.value == "{} over {}")
        );
        let beta = Kind::Equation.choices(0, "U+03B2");
        assert!(beta.iter().any(|c| c.value == "beta"));
        let scripts: Vec<_> = Kind::Equation
            .choices(0, "RARROW")
            .into_iter()
            .map(|c| c.value)
            .collect();
        assert!(scripts.iter().any(|s| s == "rarrow") && scripts.iter().any(|s| s == "RARROW"));
        assert!(Kind::Equation.choices(0, "not-an-equation").is_empty());
    }
}
