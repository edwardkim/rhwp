use super::{ObjectFeature, Viewer};
use crate::native::{
    BorderChange, BorderScope, CellAppearance, CellBlockContext, CellChange, FillChange, GridRange,
    Overlay, SelectionRect,
};
use crate::ui_features::Feature;
use crate::viewport::Rect;
use gtk::prelude::*;
use std::rc::Rc;

const WIDTHS: [&str; 16] = [
    "0.1", "0.12", "0.15", "0.2", "0.25", "0.3", "0.4", "0.5", "0.6", "0.7", "1.0", "1.5", "2.0",
    "3.0", "4.0", "5.0",
];

fn row(area: &gtk::Box, name: &str, control: &impl IsA<gtk::Widget>) {
    let group = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let label = gtk::Label::new(Some(name));
    label.set_xalign(0.0);
    label.set_hexpand(true);
    label.set_mnemonic_widget(Some(control));
    group.append(&label);
    group.append(control);
    area.append(&group);
}

fn range_label(range: GridRange, count: usize) -> String {
    format!(
        "{}행 {}열 – {}행 {}열 · {}개 셀",
        u32::from(range.start_row) + 1,
        u32::from(range.start_column) + 1,
        u32::from(range.end_row) + 1,
        u32::from(range.end_column) + 1,
        count
    )
}

// A rectangular block can contain thousands of cells. Join only touching
// edges: keep gaps between cells and clipped fragments visible.
fn cell_highlight_bands(bounds: &[Rect]) -> Vec<Rect> {
    let mut rows: Vec<Rect> = Vec::new();
    for &r in bounds {
        if let Some(last) = rows.last_mut()
            && last.y == r.y
            && last.height == r.height
            && last.x + last.width == r.x
        {
            last.width = (r.x + r.width) - last.x;
        } else {
            rows.push(r);
        }
    }
    let mut bands: Vec<Rect> = Vec::new();
    for r in rows {
        if let Some(last) = bands.last_mut()
            && last.x == r.x
            && last.width == r.width
            && last.y + last.height == r.y
        {
            last.height = (r.y + r.height) - last.y;
        } else {
            bands.push(r);
        }
    }
    bands
}

impl Viewer {
    fn preview_cells(self: &Rc<Self>, dialog: &gtk::Dialog, context: &CellBlockContext) {
        let page = context.page;
        let rects = cell_highlight_bands(&context.block.bounds)
            .into_iter()
            .map(|bounds| SelectionRect {
                page: page.index,
                bounds,
            })
            .collect();
        self.state.borrow_mut().cell_preview = Some((page, Overlay { caret: None, rects }));
        self.refresh_overlay(Some(page));
        let weak = Rc::downgrade(self);
        dialog.connect_hide(move |_| {
            if let Some(ui) = weak.upgrade() {
                let page = {
                    let mut state = ui.state.borrow_mut();
                    state.cell_preview = None;
                    state.page
                };
                ui.refresh_overlay(page);
            }
        });
    }

    fn select_range_fields(
        area: &gtk::Box,
        range: GridRange,
        rows: u16,
        cols: u16,
    ) -> [gtk::SpinButton; 4] {
        [
            ("시작 행", range.start_row, rows),
            ("시작 열", range.start_column, cols),
            ("끝 행", range.end_row, rows),
            ("끝 열", range.end_column, cols),
        ]
        .map(|(name, idx, max)| {
            let spin = gtk::SpinButton::with_range(1., f64::from(max), 1.);
            spin.set_value(f64::from(idx) + 1.);
            row(area, name, &spin);
            spin
        })
    }

    pub(crate) fn choose_cell_range(self: &Rc<Self>, context: CellBlockContext) {
        let dialog = self.input_dialog("셀 범위 선택", "다음");
        let area = dialog.content_area();
        let block = &context.block;
        let fields =
            Self::select_range_fields(&area, block.grid_range, block.row_count, block.column_count);
        let error = gtk::Label::new(None);
        area.append(&error);
        self.preview_cells(&dialog, &context);
        let weak = Rc::downgrade(self);
        dialog.connect_response(move |dialog, reply| {
            if reply == gtk::ResponseType::Accept {
                let [start_row, start_column, end_row, end_column] = fields
                    .each_ref()
                    .map(|spin| (spin.value_as_int() - 1) as u16);
                let range = GridRange {
                    start_row,
                    start_column,
                    end_row,
                    end_column,
                };
                if !range.fits(context.block.row_count, context.block.column_count) {
                    error.set_text("끝 행과 열은 시작 위치보다 앞설 수 없습니다.");
                    return;
                }
                if let Some(ui) = weak.upgrade() {
                    ui.queue_feature(Feature::Object(ObjectFeature::InspectCells(
                        context.clone(),
                        range,
                    )));
                }
            }
            dialog.close();
        });
        dialog.present();
    }

    pub(crate) fn show_cell_appearance(
        self: &Rc<Self>,
        context: CellBlockContext,
        appearance: CellAppearance,
    ) {
        let dialog = self.input_dialog("셀 테두리·배경", "적용");
        let area = dialog.content_area();
        dialog.add_button("범위 변경", gtk::ResponseType::Other(1));
        area.append(&gtk::Label::new(Some(&range_label(
            context.block.grid_range,
            context.block.selected_cell_count,
        ))));
        self.preview_cells(&dialog, &context);
        let values = &appearance.values;
        let current_fill = match values["fillType"].as_str() {
            Some("none") => "없음",
            Some("solid") => values["fillColor"].as_str().unwrap_or("혼합"),
            Some(kind) => kind,
            None => "혼합",
        };
        area.append(&gtk::Label::new(Some(&format!(
            "현재 배경 · {current_fill}"
        ))));
        let fill = gtk::DropDown::from_strings(&["유지", "색 채우기", "배경 제거"]);
        let fill_color = gtk::Entry::builder()
            .text(values["fillColor"].as_str().unwrap_or("#FFFFFF"))
            .max_length(7)
            .build();
        row(&area, "배경", &fill);
        row(&area, "배경색 (#RRGGBB)", &fill_color);
        let scope = gtk::DropDown::from_strings(&[
            "유지",
            "각 셀",
            "바깥 테두리",
            "안쪽 테두리",
            "한 셀처럼",
        ]);
        let style = gtk::DropDown::from_strings(&[
            "없음",
            "실선",
            "파선",
            "점선",
            "일점쇄선",
            "이점쇄선",
            "긴 파선",
            "원형 점선",
            "이중 실선",
            "가는 선·굵은 선",
            "굵은 선·가는 선",
            "가는 선·굵은 선·가는 선",
            "물결",
            "이중 물결",
            "굵은 입체선",
            "굵은 입체선 반전",
            "가는 입체선",
            "가는 입체선 반전",
        ]);
        let width = gtk::DropDown::from_strings(&WIDTHS);
        let edge = &values["borderLeft"];
        let uniform = edge.is_object()
            && ["borderRight", "borderTop", "borderBottom"]
                .iter()
                .all(|key| &values[*key] == edge);
        if uniform {
            style.set_selected(edge["type"].as_u64().filter(|n| *n <= 17).unwrap_or(1) as u32);
            width.set_selected(edge["width"].as_u64().filter(|n| *n < 16).unwrap_or(0) as u32);
        } else {
            style.set_selected(1);
        }
        let color = gtk::Entry::builder()
            .text(if uniform {
                edge["color"].as_str().unwrap_or("#000000")
            } else {
                "#000000"
            })
            .max_length(7)
            .build();
        row(&area, "테두리 범위", &scope);
        row(&area, "선 종류", &style);
        row(&area, "선 굵기 (mm)", &width);
        row(&area, "선 색 (#RRGGBB)", &color);
        let hint = gtk::Label::new(None);
        if !appearance.editable {
            hint.set_text("보호된 셀이 포함되어 있어 이 범위는 읽기 전용입니다.");
        } else if !uniform {
            hint.set_text("현재 테두리 속성이 서로 다릅니다.");
        }
        area.append(&hint);
        fill.set_sensitive(appearance.editable);
        scope.set_sensitive(appearance.editable);
        let update_controls = {
            let dialog = dialog.downgrade();
            let scope = scope.downgrade();
            let fill = fill.downgrade();
            let style = style.downgrade();
            let width = width.clone();
            let color = color.clone();
            let fill_color = fill_color.clone();
            Rc::new(move || {
                if let (Some(dialog), Some(scope), Some(fill), Some(style)) = (
                    dialog.upgrade(),
                    scope.upgrade(),
                    fill.upgrade(),
                    style.upgrade(),
                ) {
                    let borders = scope.selected() != 0 && appearance.editable;
                    style.set_sensitive(borders);
                    width.set_sensitive(borders && style.selected() != 0);
                    color.set_sensitive(borders && style.selected() != 0);
                    fill_color.set_sensitive(appearance.editable && fill.selected() == 1);
                    dialog.set_response_sensitive(
                        gtk::ResponseType::Accept,
                        borders || (appearance.editable && fill.selected() != 0),
                    );
                }
            })
        };
        for dropdown in [&fill, &scope, &style] {
            let update = Rc::clone(&update_controls);
            dropdown.connect_selected_notify(move |_| update());
        }
        update_controls();
        let weak = Rc::downgrade(self);
        dialog.connect_response(move |dialog, reply| {
            if reply == gtk::ResponseType::Other(1) {
                dialog.close();
                if let Some(ui) = weak.upgrade() {
                    ui.choose_cell_range(context.clone());
                }
                return;
            }
            if reply == gtk::ResponseType::Accept && appearance.editable {
                let fill = match fill.selected() {
                    1 => Some(FillChange::Solid(fill_color.text().to_string())),
                    2 => Some(FillChange::None),
                    _ => None,
                };
                let scope = match scope.selected() {
                    1 => Some(BorderScope::Each),
                    2 => Some(BorderScope::Outer),
                    3 => Some(BorderScope::Inner),
                    4 => Some(BorderScope::AsOne),
                    _ => None,
                };
                let border = scope.map(|scope| BorderChange {
                    scope,
                    style: style.selected() as u8,
                    width: width.selected() as u8,
                    color: color.text().to_string(),
                });
                let change = CellChange { border, fill };
                if let Err(error) = change.properties() {
                    hint.set_text(&error.to_string());
                    return;
                }
                if let Some(ui) = weak.upgrade() {
                    ui.queue_feature(Feature::Object(ObjectFeature::FormatCells(
                        context.clone(),
                        change,
                    )));
                }
            }
            dialog.close();
        });
        dialog.present();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn highlight_coalesces_regular_ranges_and_preserves_gaps() {
        let mut cells: Vec<_> = (0..32)
            .flat_map(|y| {
                (0..32).map(move |x| Rect {
                    x: f64::from(x),
                    y: f64::from(y),
                    width: 1.0,
                    height: 1.0,
                })
            })
            .collect();
        assert_eq!(
            cell_highlight_bands(&cells),
            vec![Rect {
                x: 0.0,
                y: 0.0,
                width: 32.0,
                height: 32.0
            }]
        );
        cells.remove(16 * 32 + 16);
        let bands = cell_highlight_bands(&cells);
        assert_eq!(
            bands.iter().map(|r| r.width * r.height).sum::<f64>(),
            1023.0
        );
        assert!(
            !bands.iter().any(|r| r.x <= 16.5
                && 16.5 < r.x + r.width
                && r.y <= 16.5
                && 16.5 < r.y + r.height)
        );
    }
}
