mod cell_block;
mod editable;
mod palette;
use super::Viewer;
use crate::native::{
    CharacterAppearance, Page, PictureContext, TableChange, TableGridAction, TableLayout,
    TablePropertyContext, Worker,
};
use crate::ui_features::{Feature, FeatureReply};
use anyhow::Result;
use gtk::{gio, prelude::*};
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::AtomicBool;

#[derive(Clone)]
pub enum ObjectFeature {
    CreateTable {
        rows: u16,
        columns: u16,
    },
    EditTable(TableGridAction),
    InspectTable,
    SelectCellRange,
    InspectCells(crate::native::CellBlockContext, crate::native::GridRange),
    FormatCells(crate::native::CellBlockContext, crate::native::CellChange),
    ObjectAt(
        crate::ui_editing::ContextPoint,
        crate::native::ObjectCapabilities,
    ),
    ChangeBodyObject {
        context: crate::native::BodyObjectContext,
        change: crate::native::BodyObjectChange,
    },
    ResizePicture {
        context: PictureContext,
        width: u32,
        height: u32,
    },
    ExportOriginal(PictureContext),
    SaveOriginal(crate::native::OriginalPicture, PathBuf),
    DeletePicture(PictureContext),
    DeleteTable,
    TableProperties,
    TableSize,
    SetTableProperties {
        context: TablePropertyContext,
        change: TableChange,
    },
    Style(CharacterAppearance),
    InsertPicture(PathBuf),
    InsertEquation {
        script: String,
        font_size: u32,
    },
}

impl ObjectFeature {
    pub fn execute(
        self,
        worker: &mut Worker,
        page: Page,
        stop: &AtomicBool,
    ) -> Result<FeatureReply> {
        let edit = match self {
            Self::CreateTable { rows, columns } => worker.create_table(page, rows, columns, stop),
            Self::EditTable(action) => worker.edit_table_grid(page, action, stop),
            Self::ObjectAt(point, caps) => {
                let object = if point.source.same_document_revision(page) {
                    worker.object_at(page, point.sheet, point.x, point.y, caps, stop)?
                } else {
                    None
                };
                return Ok(FeatureReply::ObjectMenu(point, object));
            }
            Self::ChangeBodyObject { context, change } => {
                worker.change_body_object(page, &context, change, stop)
            }
            Self::ResizePicture {
                context,
                width,
                height,
            } => worker.resize_picture(page, &context, width, height, stop),
            Self::ExportOriginal(context) => {
                return worker
                    .original_picture(page, &context, stop)
                    .map(FeatureReply::OriginalPicture);
            }
            Self::SaveOriginal(original, path) => {
                worker.save_original_picture(page, &original, &path, stop)?;
                return Ok(FeatureReply::Status("원본 그림을 저장했습니다.".into()));
            }
            Self::DeletePicture(context) => {
                return worker
                    .delete_picture(page, &context, stop)
                    .map(FeatureReply::ObjectEditInPlace);
            }
            Self::DeleteTable => {
                return worker
                    .delete_table(page, stop)
                    .map(FeatureReply::ObjectEditInPlace);
            }
            Self::TableProperties => {
                return worker
                    .table_properties(page, stop)
                    .map(FeatureReply::TableProperties);
            }
            Self::TableSize => {
                return worker
                    .table_properties(page, stop)
                    .map(FeatureReply::TableSize);
            }
            Self::SetTableProperties { context, change } => {
                worker.set_table_properties(page, &context, &change, stop)
            }
            Self::SelectCellRange => {
                return worker
                    .cell_block(page, None, stop)
                    .map(FeatureReply::CellRange);
            }
            Self::InspectCells(context, range) => {
                let block = worker.cell_block(page, Some(&(context, range)), stop)?;
                let appearance = worker.cell_appearance(&block, stop)?;
                return Ok(FeatureReply::CellAppearance(block, appearance));
            }
            Self::FormatCells(context, change) => {
                return worker
                    .format_cells(page, &context, &change, stop)
                    .map(FeatureReply::ObjectEditInPlace);
            }
            Self::InspectTable => {
                let table = worker.table_grid(page, stop)?;
                let mode = if table.grid_editable {
                    "편집 가능"
                } else {
                    "편집 제한"
                };
                return Ok(FeatureReply::Status(format!(
                    "{}행 × {}열 · {mode}",
                    table.row_count, table.column_count
                )));
            }
            Self::Style(style) => worker.change_character_appearance(page, style, stop),
            Self::InsertPicture(path) => worker.insert_picture(page, &path, stop),
            Self::InsertEquation { script, font_size } => {
                worker.insert_equation(page, &script, font_size, stop)
            }
        }?;
        Ok(FeatureReply::Edit(edit))
    }
}

pub fn read_capabilities(worker: &Worker) -> Result<FeatureReply> {
    worker.object_capabilities().map(FeatureReply::Capabilities)
}

impl Viewer {
    pub(super) fn attach_objects(self: &Rc<Self>, app: &gtk::Application, menu: &gio::Menu) {
        let insert = gio::Menu::new();
        for (label, action, activate) in [
            (
                "표 삽입…",
                "insert-table",
                Self::choose_table as fn(&Rc<Self>),
            ),
            ("문자표…", "insert-symbol", Self::choose_symbol),
            ("그림 삽입…", "insert-picture", Self::choose_picture),
            ("수식 삽입…", "insert-equation", Self::choose_equation),
        ] {
            self.action(app, action, &[], activate);
            self.enable_object_action(action, false);
            insert.append(Some(label), Some(&format!("win.{action}")));
        }
        let table = gio::Menu::new();
        self.action(app, "cell-block-format", &[], |ui| {
            ui.queue_feature(Feature::Object(ObjectFeature::SelectCellRange));
        });
        self.enable_object_action("cell-block-format", false);
        table.append(Some("셀 범위 테두리·배경…"), Some("win.cell-block-format"));
        for (label, name, action) in TABLE_ACTIONS {
            let command = gio::SimpleAction::new(name, None);
            command.set_enabled(false);
            let weak = Rc::downgrade(self);
            command.connect_activate(move |_, _| {
                if let Some(ui) = weak.upgrade() {
                    ui.queue_feature(Feature::Object(ObjectFeature::EditTable(action)));
                }
            });
            self.window.add_action(&command);
            table.append(Some(label), Some(&format!("win.{name}")));
        }
        self.action(app, "table-size-status", &[], |ui| {
            ui.queue_feature(Feature::Object(ObjectFeature::InspectTable))
        });
        self.enable_object_action("table-size-status", false);
        self.action(app, "table-properties", &[], |ui| {
            ui.queue_feature(Feature::Object(ObjectFeature::TableProperties))
        });
        self.action(app, "table-size", &[], |ui| {
            ui.queue_feature(Feature::Object(ObjectFeature::TableSize))
        });
        self.action(app, "delete-table", &[], |ui| {
            ui.queue_feature(Feature::Object(ObjectFeature::DeleteTable))
        });
        self.enable_object_action("delete-table", false);
        table.append(Some("표 삭제"), Some("win.delete-table"));
        self.enable_object_action("table-properties", false);
        self.enable_object_action("table-size", false);
        table.append(Some("표 속성…"), Some("win.table-properties"));
        table.append(Some("표 크기…"), Some("win.table-size"));
        table.append(Some("현재 표 행·열 수 확인"), Some("win.table-size-status"));
        self.attach_optional_styles(app, menu);
        menu.append_submenu(Some("삽입"), &insert);
        menu.append_submenu(Some("표"), &table);
    }

    fn attach_optional_styles(self: &Rc<Self>, app: &gtk::Application, menu: &gio::Menu) {
        self.action(app, "italic", &["<Primary>i"], |ui| {
            ui.queue_feature(Feature::Object(ObjectFeature::Style(
                CharacterAppearance::Italic,
            )))
        });
        self.action(app, "underline", &["<Primary>u"], |ui| {
            ui.queue_feature(Feature::Object(ObjectFeature::Style(
                CharacterAppearance::Underline,
            )))
        });
        self.action(app, "strike-through", &[], |ui| {
            ui.queue_feature(Feature::Object(ObjectFeature::Style(
                CharacterAppearance::Strikethrough,
            )))
        });
        self.action(app, "font-family", &[], Self::choose_font_family);
        self.action(app, "text-color", &[], |ui| ui.choose_color(false));
        self.action(app, "highlight", &[], |ui| ui.choose_color(true));
        let appearance = gio::Menu::new();
        for (label, action) in [
            ("기울임 전환", "italic"),
            ("밑줄 전환", "underline"),
            ("취소선 전환", "strike-through"),
            ("글꼴…", "font-family"),
            ("글자색…", "text-color"),
            ("형광펜…", "highlight"),
        ] {
            self.enable_object_action(action, false);
            appearance.append(Some(label), Some(&format!("win.{action}")));
        }
        menu.append_submenu(Some("글자 모양"), &appearance);
    }

    fn choose_font_family(self: &Rc<Self>) {
        let dialog = gtk::FontChooserDialog::new(Some("글꼴"), Some(&self.window));
        dialog.set_modal(true);
        let weak = Rc::downgrade(self);
        dialog.connect_response(move |dialog, response| {
            if response == gtk::ResponseType::Ok
                && let Some(ui) = weak.upgrade()
                && let Some(family) = dialog.font_desc().and_then(|desc| desc.family())
            {
                ui.queue_feature(Feature::Object(ObjectFeature::Style(
                    CharacterAppearance::FontFamily(family.into()),
                )));
            }
            dialog.close();
        });
        dialog.present();
    }

    fn choose_color(self: &Rc<Self>, highlight: bool) {
        let title = if highlight { "형광펜" } else { "글자색" };
        let dialog = gtk::ColorChooserDialog::new(Some(title), Some(&self.window));
        dialog.set_modal(true);
        dialog.set_use_alpha(false);
        let weak = Rc::downgrade(self);
        dialog.connect_response(move |dialog, response| {
            if response == gtk::ResponseType::Ok
                && let Some(ui) = weak.upgrade()
            {
                let rgba = dialog.rgba();
                let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
                let rgb = format!(
                    "#{:02X}{:02X}{:02X}",
                    channel(rgba.red()),
                    channel(rgba.green()),
                    channel(rgba.blue())
                );
                let appearance = if highlight {
                    CharacterAppearance::Highlight(rgb)
                } else {
                    CharacterAppearance::TextColor(rgb)
                };
                ui.queue_feature(Feature::Object(ObjectFeature::Style(appearance)));
            }
            dialog.close();
        });
        dialog.present();
    }

    fn enable_object_action(&self, name: &str, enabled: bool) {
        if let Some(action) = self
            .window
            .lookup_action(name)
            .and_downcast::<gio::SimpleAction>()
        {
            action.set_enabled(enabled);
        }
    }

    pub(super) fn refresh_object_actions(&self) {
        let state = self.state.borrow();
        let capabilities = state.object_capabilities;
        let editable = state.page.is_some() && state.editor.has_selection && !state.file_busy();
        self.enable_object_action(
            "delete-table",
            editable
                && capabilities.delete_table_and_picture_objects
                && state
                    .editor
                    .selection
                    .as_ref()
                    .is_some_and(|s| s.focus_in_body_table()),
        );
        self.enable_object_action(
            "cell-block-format",
            editable && capabilities.supports_cell_blocks() && state.editor.in_cell,
        );
        for action in ["table-properties", "table-size"] {
            self.enable_object_action(
                action,
                editable && capabilities.table_object_properties && state.editor.in_cell,
            );
        }
        self.enable_object_action("insert-symbol", editable);
        self.enable_object_action("insert-table", editable && capabilities.create_table);
        self.enable_object_action("insert-picture", editable && capabilities.insert_picture);
        self.enable_object_action(
            "insert-equation",
            editable && capabilities.insert_equation && !state.editor.in_cell,
        );
        self.enable_object_action(
            "table-size-status",
            editable && capabilities.table_grid_editing && state.editor.in_cell,
        );
        for action in ["italic", "underline", "strike-through"] {
            self.enable_object_action(
                action,
                editable && capabilities.character_decoration_formatting,
            );
        }
        for action in ["font-family", "text-color"] {
            self.enable_object_action(
                action,
                editable && capabilities.character_font_color_formatting,
            );
        }
        self.enable_object_action(
            "highlight",
            editable && capabilities.character_highlight_formatting,
        );
        for (_, action, _) in TABLE_ACTIONS {
            self.enable_object_action(
                action,
                editable && capabilities.table_grid_editing && state.editor.in_cell,
            );
        }
    }

    fn input_dialog(&self, title: &str, confirm: &str) -> gtk::Dialog {
        let dialog = gtk::Dialog::builder()
            .title(title)
            .modal(true)
            .transient_for(&self.window)
            .build();
        dialog.add_button("취소", gtk::ResponseType::Cancel);
        dialog.add_button(confirm, gtk::ResponseType::Accept);
        dialog.set_default_response(gtk::ResponseType::Accept);
        dialog.content_area().set_spacing(8);
        dialog.content_area().set_margin_start(16);
        dialog.content_area().set_margin_end(16);
        dialog.content_area().set_margin_top(12);
        dialog.content_area().set_margin_bottom(12);
        dialog
    }

    pub(super) fn show_picture_properties(self: &Rc<Self>, context: PictureContext) {
        let picture = &context.picture;
        let props = &picture.properties;
        const MM: f64 = 25.4 / 7200.0;
        let editable = picture.can_resize && context.maximum > 0;
        let dialog = self.input_dialog("그림 속성", if editable { "적용" } else { "닫기" });
        let area = dialog.content_area();
        let mut detail = format!(
            "원본 {:.2} × {:.2} mm",
            f64::from(props.original_width) * MM,
            f64::from(props.original_height) * MM
        );
        if props.size_protect {
            detail.push_str(" · 크기 보호");
        }
        if props.locked {
            detail.push_str(" · 개체 잠금");
        }
        if !editable {
            detail.push_str(" · 읽기 전용");
        }
        area.append(&gtk::Label::new(Some(&detail)));
        let dimension = |label: &str, value: u32| {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            let name = gtk::Label::new(Some(label));
            let spin =
                gtk::SpinButton::with_range(0.0, f64::from(context.maximum.max(value)) * MM, 0.1);
            spin.set_digits(4);
            spin.set_value(f64::from(value) * MM);
            spin.set_sensitive(editable);
            name.set_mnemonic_widget(Some(&spin));
            row.append(&name);
            row.append(&spin);
            area.append(&row);
            spin
        };
        let width = dimension("너비 (mm)", props.width);
        let height = dimension("높이 (mm)", props.height);
        let keep_aspect = gtk::CheckButton::with_label("가로세로 비율 유지");
        let has_ratio = props.width > 0 && props.height > 0;
        keep_aspect.set_active(has_ratio);
        keep_aspect.set_sensitive(editable && has_ratio);
        area.append(&keep_aspect);
        let aspect = Rc::new(Cell::new((props.width, props.height)));
        let syncing = Rc::new(Cell::new(false));
        let units = |spin: &gtk::SpinButton| (spin.value() / MM).round() as u32;
        {
            let aspect = aspect.clone();
            let (w, h) = (width.downgrade(), height.downgrade());
            keep_aspect.connect_toggled(move |toggle| {
                if toggle.is_active()
                    && let (Some(w), Some(h)) = (w.upgrade(), h.upgrade())
                {
                    aspect.set((units(&w), units(&h)));
                }
            });
        }
        for (source, other, horizontal) in [(&width, &height, true), (&height, &width, false)] {
            let other = other.downgrade();
            let (aspect, syncing, toggle) =
                (aspect.clone(), syncing.clone(), keep_aspect.downgrade());
            let limit = context.maximum;
            source.connect_value_changed(move |source| {
                if syncing.get() || !toggle.upgrade().is_some_and(|t| t.is_active()) {
                    return;
                }
                let Some(other) = other.upgrade() else { return };
                let (w, h) = aspect.get();
                let (axis, cross) = if horizontal { (w, h) } else { (h, w) };
                if let Some((requested, matched)) =
                    proportional_picture_size(units(source), axis, cross, limit)
                {
                    syncing.set(true);
                    source.set_value(f64::from(requested) * MM);
                    other.set_value(f64::from(matched) * MM);
                    syncing.set(false);
                }
            });
        }
        if editable
            && [props.original_width, props.original_height]
                .iter()
                .all(|v| (1..=context.maximum).contains(v))
        {
            let restore = gtk::Button::with_label("원본 크기로");
            let fields = (width.clone(), height.clone());
            let original = (props.original_width, props.original_height);
            restore.connect_clicked(move |_| {
                syncing.set(true);
                fields.0.set_value(f64::from(original.0) * MM);
                fields.1.set_value(f64::from(original.1) * MM);
                aspect.set(original);
                syncing.set(false);
            });
            area.append(&restore);
        }
        let weak = Rc::downgrade(self);
        dialog.connect_response(move |dialog, response| {
            if response == gtk::ResponseType::Accept
                && editable
                && let Some(ui) = weak.upgrade()
            {
                width.update();
                height.update();
                let (w, h) = (
                    (width.value() / MM).round() as u32,
                    (height.value() / MM).round() as u32,
                );
                if w == 0 || h == 0 || w > context.maximum || h > context.maximum {
                    ui.show_status("지원되는 범위의 너비와 높이를 입력해 주세요.");
                    return;
                }
                ui.queue_feature(Feature::Object(ObjectFeature::ResizePicture {
                    context: context.clone(),
                    width: w,
                    height: h,
                }));
            }
            dialog.close();
        });
        dialog.present();
    }

    pub(super) fn show_table_size(self: &Rc<Self>, context: TablePropertyContext) {
        let table = &context.table;
        let editable = table.can_resize && table.editable;
        let dialog = self.input_dialog("표 크기", if editable { "적용" } else { "닫기" });
        let grid = gtk::Grid::builder()
            .column_spacing(12)
            .row_spacing(6)
            .sensitive(editable)
            .build();
        let width = object_measurement(
            &grid,
            0,
            "너비 (mm)",
            table.properties.table_width.into(),
            1,
            i32::MAX,
        );
        let height = object_measurement(
            &grid,
            1,
            "높이 (mm)",
            table.properties.table_height.into(),
            1,
            i32::MAX,
        );
        dialog.content_area().append(&grid);
        if !editable {
            dialog
                .content_area()
                .append(&gtk::Label::new(Some("이 표의 크기는 읽기 전용입니다.")));
        }
        self.connect_table_change(&dialog, context, editable, move || TableChange::Size {
            width: measurement_units(&width) as u32,
            height: measurement_units(&height) as u32,
        });
        dialog.present();
    }

    pub(super) fn show_table_properties(self: &Rc<Self>, context: TablePropertyContext) {
        let table = &context.table;
        let editable = table.editable;
        let dialog = self.input_dialog("표 속성", if editable { "적용" } else { "닫기" });
        let suffix = if editable { "" } else { " · 읽기 전용" };
        dialog.content_area().append(&gtk::Label::new(Some(&format!(
            "{}행 × {}열{suffix}",
            table.row_count, table.column_count
        ))));
        let layout = &table.properties.layout;
        let grid = gtk::Grid::builder()
            .column_spacing(12)
            .row_spacing(6)
            .sensitive(editable)
            .build();
        let measurements = [
            ("셀 간격 (mm)", layout.cell_spacing),
            ("셀 기본 여백 왼쪽 (mm)", layout.padding_left),
            ("셀 기본 여백 오른쪽 (mm)", layout.padding_right),
            ("셀 기본 여백 위쪽 (mm)", layout.padding_top),
            ("셀 기본 여백 아래쪽 (mm)", layout.padding_bottom),
            ("표 바깥 여백 왼쪽 (mm)", layout.outer_left),
            ("표 바깥 여백 오른쪽 (mm)", layout.outer_right),
            ("표 바깥 여백 위쪽 (mm)", layout.outer_top),
            ("표 바깥 여백 아래쪽 (mm)", layout.outer_bottom),
        ];
        let fields = std::array::from_fn(|row| {
            let (label, value) = measurements[row];
            object_measurement(&grid, row as i32, label, value.into(), 0, i16::MAX.into())
        });
        let page_break =
            gtk::DropDown::from_strings(&["나누지 않음", "셀 단위로 나눔", "글줄 단위로 나눔"]);
        page_break.set_selected(layout.page_break.into());
        page_break.set_sensitive(editable);
        let caption = gtk::Label::builder()
            .label("쪽 경계에서")
            .xalign(0.0)
            .build();
        caption.set_mnemonic_widget(Some(&page_break));
        grid.attach(&caption, 0, 9, 1, 1);
        grid.attach(&page_break, 1, 9, 1, 1);
        let header = gtk::CheckButton::with_label("제목 줄 반복");
        header.set_active(layout.repeat_header);
        header.set_sensitive(editable);
        grid.attach(&header, 0, 10, 2, 1);
        let scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_width(true)
            .propagate_natural_height(true)
            .max_content_height(440)
            .child(&grid)
            .build();
        dialog.content_area().append(&scroll);
        let original_page_break = layout.page_break;
        self.connect_table_change(&dialog, context, editable, move || {
            let [
                cell_spacing,
                padding_left,
                padding_right,
                padding_top,
                padding_bottom,
                outer_left,
                outer_right,
                outer_top,
                outer_bottom,
            ] = fields.each_ref().map(|spin| measurement_units(spin) as i16);
            TableChange::Layout(TableLayout {
                cell_spacing,
                padding_left,
                padding_right,
                padding_top,
                padding_bottom,
                outer_left,
                outer_right,
                outer_top,
                outer_bottom,
                page_break: u8::try_from(page_break.selected()).unwrap_or(original_page_break),
                repeat_header: header.is_active(),
            })
        });
        dialog.present();
    }

    fn connect_table_change(
        self: &Rc<Self>,
        dialog: &gtk::Dialog,
        context: TablePropertyContext,
        editable: bool,
        read: impl Fn() -> TableChange + 'static,
    ) {
        let weak = Rc::downgrade(self);
        dialog.connect_response(move |dialog, response| {
            if response == gtk::ResponseType::Accept
                && editable
                && let Some(ui) = weak.upgrade()
            {
                ui.queue_feature(Feature::Object(ObjectFeature::SetTableProperties {
                    context: context.clone(),
                    change: read(),
                }));
            }
            dialog.close();
        });
    }

    fn choose_table(self: &Rc<Self>) {
        let dialog = self.input_dialog("표 삽입", "삽입");
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let rows = gtk::SpinButton::with_range(1.0, 32.0, 1.0);
        let columns = gtk::SpinButton::with_range(1.0, 32.0, 1.0);
        rows.set_value(2.0);
        columns.set_value(2.0);
        row.append(&gtk::Label::new(Some("행")));
        row.append(&rows);
        row.append(&gtk::Label::new(Some("열")));
        row.append(&columns);
        dialog.content_area().append(&row);
        let weak = Rc::downgrade(self);
        dialog.connect_response(move |dialog, response| {
            if response == gtk::ResponseType::Accept
                && let Some(ui) = weak.upgrade()
            {
                ui.queue_feature(Feature::Object(ObjectFeature::CreateTable {
                    rows: rows.value_as_int() as u16,
                    columns: columns.value_as_int() as u16,
                }));
            }
            dialog.close();
        });
        dialog.present();
    }

    pub(super) fn choose_original_destination(
        self: &Rc<Self>,
        original: crate::native::OriginalPicture,
    ) {
        if self.chooser.borrow().is_some()
            || !self
                .state
                .borrow()
                .page
                .is_some_and(|p| p.same_document_revision(original.source))
        {
            return;
        }
        let chooser = gtk::FileChooserNative::builder()
            .title("그림 원본 저장")
            .transient_for(&self.window)
            .modal(true)
            .action(gtk::FileChooserAction::Save)
            .accept_label("저장")
            .cancel_label("취소")
            .build();
        chooser.set_current_name(&format!("그림.{}", original.extension));
        let filter = gtk::FileFilter::new();
        filter.set_name(Some(&format!(
            "{} 원본 그림",
            original.extension.to_ascii_uppercase()
        )));
        filter.add_pattern(&format!("*.{}", original.extension));
        chooser.add_filter(&filter);
        let weak = Rc::downgrade(self);
        chooser.connect_response(move |dialog, response| {
            let Some(ui) = weak.upgrade() else { return };
            ui.chooser.take();
            if response == gtk::ResponseType::Accept
                && let Some(path) = dialog.file().and_then(|f| f.path())
            {
                ui.queue_feature(Feature::Object(ObjectFeature::SaveOriginal(
                    original.clone(),
                    path,
                )));
            }
        });
        self.chooser.replace(Some(chooser.clone()));
        chooser.show();
    }

    fn choose_picture(self: &Rc<Self>) {
        if self.chooser.borrow().is_some() {
            return;
        }
        let chooser = gtk::FileChooserNative::builder()
            .title("그림 삽입")
            .transient_for(&self.window)
            .modal(true)
            .action(gtk::FileChooserAction::Open)
            .accept_label("삽입")
            .cancel_label("취소")
            .build();
        let filter = gtk::FileFilter::new();
        filter.set_name(Some("PNG, JPEG 그림"));
        filter.add_mime_type("image/png");
        filter.add_mime_type("image/jpeg");
        chooser.add_filter(&filter);
        let weak = Rc::downgrade(self);
        chooser.connect_response(move |dialog, response| {
            let Some(ui) = weak.upgrade() else { return };
            ui.chooser.take();
            if response == gtk::ResponseType::Accept
                && let Some(path) = dialog.file().and_then(|file| file.path())
            {
                ui.queue_feature(Feature::Object(ObjectFeature::InsertPicture(path)));
            }
        });
        self.chooser.replace(Some(chooser.clone()));
        chooser.show();
    }

    fn choose_equation(self: &Rc<Self>) {
        let Some(target) = self.insertion_target() else {
            return;
        };
        let dialog = self.input_dialog("수식 삽입", "삽입");
        let script = gtk::TextView::builder()
            .wrap_mode(gtk::WrapMode::WordChar)
            .build();
        let label = gtk::Label::new(Some("한글 수식 스크립트"));
        label.set_mnemonic_widget(Some(&script));
        script.update_property(&[gtk::accessible::Property::Label("한글 수식 스크립트")]);
        dialog.content_area().append(&label);
        let scroll = gtk::ScrolledWindow::builder()
            .min_content_width(300)
            .min_content_height(80)
            .child(&script)
            .build();
        dialog.content_area().append(&scroll);
        self.add_template_button(&dialog, &script);
        let size = gtk::SpinButton::with_range(1.0, 200.0, 0.5);
        size.set_value(11.0);
        size.set_digits(2);
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let size_label = gtk::Label::new(Some("글자 크기 (pt)"));
        size_label.set_mnemonic_widget(Some(&size));
        row.append(&size_label);
        row.append(&size);
        dialog.content_area().append(&row);
        let weak = Rc::downgrade(self);
        dialog.connect_response(move |dialog, response| {
            if response == gtk::ResponseType::Accept
                && let Some(ui) = weak.upgrade()
                && ui.insert_target_matches(&target)
            {
                let buffer = script.buffer();
                let (start, end) = buffer.bounds();
                size.update();
                ui.queue_feature(Feature::Object(ObjectFeature::InsertEquation {
                    script: buffer.text(&start, &end, true).to_string(),
                    font_size: (size.value() * 100.0).round() as u32,
                }));
            }
            dialog.close();
        });
        dialog.present();
    }
}

fn proportional_picture_size(
    requested: u32,
    axis: u32,
    cross: u32,
    limit: u32,
) -> Option<(u32, u32)> {
    if [requested, axis, cross, limit].contains(&0) {
        return None;
    }
    let scaled = |value, from: u32, to| {
        (u64::from(value) * u64::from(to) + u64::from(from) / 2) / u64::from(from)
    };
    let requested = requested.min(limit);
    let other = scaled(requested, axis, cross);
    if other > u64::from(limit) {
        Some(((scaled(limit, cross, axis) as u32).max(1), limit))
    } else {
        Some((requested, (other as u32).max(1)))
    }
}

const MM_PER_HWPUNIT: f64 = 25.4 / 7200.0;

fn object_measurement(
    grid: &gtk::Grid,
    row: i32,
    label: &str,
    units: f64,
    min: i32,
    max: i32,
) -> gtk::SpinButton {
    let spin = gtk::SpinButton::with_range(
        f64::from(min).min(units) * MM_PER_HWPUNIT,
        f64::from(max).max(units) * MM_PER_HWPUNIT,
        0.1,
    );
    spin.set_digits(4);
    spin.set_value(units * MM_PER_HWPUNIT);
    spin.set_sensitive(grid.is_sensitive());
    let caption = gtk::Label::builder().label(label).xalign(0.0).build();
    caption.set_mnemonic_widget(Some(&spin));
    grid.attach(&caption, 0, row, 1, 1);
    grid.attach(&spin, 1, row, 1, 1);
    spin
}

fn measurement_units(spin: &gtk::SpinButton) -> i64 {
    spin.update();
    (spin.value() / MM_PER_HWPUNIT).round() as i64
}

const TABLE_ACTIONS: [(&str, &str, TableGridAction); 6] = [
    (
        "위에 행 삽입",
        "insert-row-above",
        TableGridAction::InsertRowAbove,
    ),
    (
        "아래에 행 삽입",
        "insert-row-below",
        TableGridAction::InsertRowBelow,
    ),
    (
        "왼쪽에 열 삽입",
        "insert-column-left",
        TableGridAction::InsertColumnLeft,
    ),
    (
        "오른쪽에 열 삽입",
        "insert-column-right",
        TableGridAction::InsertColumnRight,
    ),
    ("행 삭제", "delete-row", TableGridAction::DeleteRow),
    ("열 삭제", "delete-column", TableGridAction::DeleteColumn),
];

#[cfg(test)]
mod picture_tests {
    use super::proportional_picture_size;

    #[test]
    fn linked_dimensions_round_in_native_units_and_obey_both_limits() {
        assert_eq!(proportional_picture_size(7, 3, 2, 100), Some((7, 5)));
        assert_eq!(proportional_picture_size(90, 2, 3, 100), Some((67, 100)));
        assert_eq!(proportional_picture_size(9, 0, 4, 100), None);
    }
}
