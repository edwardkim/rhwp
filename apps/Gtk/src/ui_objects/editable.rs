use super::{MM_PER_HWPUNIT, ObjectFeature, measurement_units, object_measurement};
use crate::Viewer;
use crate::native::{BodyObject, BodyObjectChange, BodyObjectContext};
use crate::ui_features::Feature;
use gtk::prelude::*;
use std::rc::Rc;

impl Viewer {
    pub(crate) fn show_body_object(self: &Rc<Self>, context: BodyObjectContext) {
        let editable = context.editable;
        let confirm = if editable { "적용" } else { "닫기" };
        match &context.object {
            BodyObject::Shape {
                shape_type,
                width,
                height,
            } => {
                let dialog = self.input_dialog("도형 속성", confirm);
                let area = dialog.content_area();
                let mode = if editable { "" } else { " · 읽기 전용" };
                area.append(&gtk::Label::new(Some(&format!(
                    "{}{mode}",
                    shape_type.name()
                ))));
                let grid = gtk::Grid::builder()
                    .column_spacing(12)
                    .row_spacing(6)
                    .sensitive(editable)
                    .build();
                let measure = |row, label, value: u32| {
                    object_measurement(
                        &grid,
                        row,
                        label,
                        value.into(),
                        context.limits.min_shape_size as i32,
                        context.limits.max_shape_size as i32,
                    )
                };
                let width = measure(0, "너비 (mm)", *width);
                let height = measure(1, "높이 (mm)", *height);
                area.append(&grid);
                self.connect_body_object_change(&dialog, context, move || {
                    BodyObjectChange::Shape {
                        width: measurement_units(&width) as u32,
                        height: measurement_units(&height) as u32,
                    }
                });
                dialog.present();
            }
            BodyObject::Equation {
                script,
                font_size,
                width,
                height,
            } => {
                let dialog = self.input_dialog("수식 속성", confirm);
                let area = dialog.content_area();
                let mode = if editable { "" } else { " · 읽기 전용" };
                area.append(&gtk::Label::new(Some(&format!(
                    "{:.2} × {:.2} mm{mode}",
                    f64::from(*width) * MM_PER_HWPUNIT,
                    f64::from(*height) * MM_PER_HWPUNIT
                ))));
                let editor = gtk::TextView::builder()
                    .wrap_mode(gtk::WrapMode::WordChar)
                    .editable(editable)
                    .accepts_tab(false)
                    .monospace(true)
                    .build();
                let label = gtk::Label::builder()
                    .label("한글 수식 스크립트")
                    .xalign(0.0)
                    .build();
                label.set_mnemonic_widget(Some(&editor));
                area.append(&label);
                let buffer = editor.buffer();
                if let Some(script) = script {
                    buffer.set_text(script);
                } else {
                    area.append(&gtk::Label::new(Some(
                        "수식이 표시할 수 있는 범위를 초과합니다.",
                    )));
                }
                let scroll = gtk::ScrolledWindow::builder()
                    .min_content_width(300)
                    .min_content_height(100)
                    .child(&editor)
                    .build();
                area.append(&scroll);
                if editable {
                    self.add_template_button(&dialog, &editor);
                }
                let pt = |units: u32| f64::from(units) / 100.0;
                let font = gtk::SpinButton::with_range(
                    pt(context.limits.min_equation_font_size.min(*font_size)),
                    pt(context.limits.max_equation_font_size.max(*font_size)),
                    0.5,
                );
                font.set_digits(2);
                font.set_sensitive(editable);
                font.set_value(pt(*font_size));
                let label = gtk::Label::new(Some("글자 크기 (pt)"));
                label.set_mnemonic_widget(Some(&font));
                let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                row.append(&label);
                row.append(&font);
                area.append(&row);
                self.connect_body_object_change(&dialog, context, move || {
                    font.update();
                    let (start, end) = buffer.bounds();
                    BodyObjectChange::Equation {
                        script: buffer.text(&start, &end, true).into(),
                        font_size: (font.value() * 100.0).round() as u32,
                    }
                });
                dialog.present();
            }
        }
    }

    fn connect_body_object_change(
        self: &Rc<Self>,
        dialog: &gtk::Dialog,
        context: BodyObjectContext,
        read: impl Fn() -> BodyObjectChange + 'static,
    ) {
        let weak = Rc::downgrade(self);
        dialog.connect_response(move |dialog, response| {
            if response == gtk::ResponseType::Accept
                && context.editable
                && let Some(ui) = weak.upgrade()
            {
                ui.queue_feature(Feature::Object(ObjectFeature::ChangeBodyObject {
                    context: context.clone(),
                    change: read(),
                }));
            }
            dialog.close();
        });
    }
}
