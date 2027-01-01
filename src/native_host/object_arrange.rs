//! 개체 묶기·풀기와 앞뒤 순서, 표·그림·도형의 캡션, 차트 데이터.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::document_core::native_interaction::{
    NativeCellPathEntry, NativeTextPosition, NativeTextSelection,
};
use crate::document_core::{DocumentCore, TABLE_CAPTION_CELL_SENTINEL};
use crate::model::control::Control;
use crate::model::shape::{Caption, CaptionDirection, CaptionVertAlign, ShapeObject};

use super::editable_object::NativeObjectAddress;
use super::editor::{NativeEditOutcome, NativeEditor};
use super::object_deletion::{can_delete_control, object_start, selection_after_delete};
use super::{NativeDocumentSession, NativeHostError};

const MAX_GROUP_OBJECTS: usize = 256;
const MAX_CHART_EDIT_BYTES: usize = 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeObjectOrder {
    Front,
    Back,
    Forward,
    Backward,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeCaptionSide {
    Left,
    Right,
    Top,
    Bottom,
}

/// 옆에 놓은 캡션이 개체의 어느 높이에 맞는지.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeCaptionAlign {
    Top,
    Center,
    Bottom,
}

/// 캡션의 자리와 크기. 길이는 HWPUNIT이다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeCaptionLayout {
    pub side: NativeCaptionSide,
    #[serde(default = "top")]
    pub align: NativeCaptionAlign,
    pub width: u32,
    pub spacing: i16,
}

fn top() -> NativeCaptionAlign {
    NativeCaptionAlign::Top
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NativeObjectArrangeAction {
    /// 같은 쪽 본문에 놓인 그림과 도형을 하나로 묶는다.
    Group {
        objects: Vec<NativeObjectAddress>,
    },
    Ungroup {
        object: NativeObjectAddress,
    },
    Order {
        object: NativeObjectAddress,
        to: NativeObjectOrder,
    },
    /// 캡션을 만들거나 자리를 바꾸고 커서를 캡션 끝에 둔다. `layout`이 없으면 있는 캡션은 그대로
    /// 두고, 없는 캡션은 아래쪽에 만든다.
    SetCaption {
        object: NativeObjectAddress,
        #[serde(default)]
        layout: Option<NativeCaptionLayout>,
    },
    RemoveCaption {
        object: NativeObjectAddress,
    },
    /// 그림·도형·수식·차트를 지운다. 표는 `deleteTableObject`가 지운다.
    Delete {
        object: NativeObjectAddress,
    },
    /// 차트의 항목·계열 이름과 값을 바꾼다.
    SetChartData {
        object: NativeObjectAddress,
        data: NativeChartData,
    },
}

/// 차트에 든 표. 항목을 주면 모든 계열은 값이 항목 수만큼 있어야 한다.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeChartData {
    /// 계열마다 항목이 다르거나 항목이 여러 층인 차트는 항목을 고칠 수 없으므로 빼고 준다.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
    pub series: Vec<NativeChartSeries>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeChartSeries {
    #[serde(default)]
    pub name: Option<String>,
    /// 숫자를 적은 글. 빈 글은 값이 없다는 뜻이다.
    pub values: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeCaption {
    pub layout: NativeCaptionLayout,
    pub text: String,
    /// 캡션 첫 문단의 시작.
    pub start: NativeTextPosition,
}

/// 캡션을 다루는 화면이 쓰는 개체 정보.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeObjectState {
    /// 고칠 수 있는 개체인지.
    pub editable: bool,
    pub can_group: bool,
    pub can_ungroup: bool,
    pub can_order: bool,
    pub can_caption: bool,
    pub can_delete: bool,
    pub caption: Option<NativeCaption>,
    pub is_chart: bool,
}

impl NativeDocumentSession {
    pub fn object_state(
        &self,
        revision: u64,
        address: NativeObjectAddress,
    ) -> Result<NativeObjectState, NativeHostError> {
        self.check_revision(revision)?;
        let core = self.document();
        let (control, editable) = resolve(core, address)?;
        let caption = object_caption(control)
            .map(|caption| {
                let start = caption_position(address, control, 0)?;
                Ok::<_, NativeHostError>(NativeCaption {
                    layout: caption_layout(caption),
                    text: caption
                        .paragraphs
                        .iter()
                        .map(|paragraph| paragraph.text.as_str())
                        .collect::<Vec<_>>()
                        .join("\n"),
                    start,
                })
            })
            .transpose()?;
        Ok(NativeObjectState {
            editable,
            can_group: editable && matches!(control, Control::Shape(_) | Control::Picture(_)),
            can_ungroup: editable
                && matches!(control, Control::Shape(shape) if matches!(**shape, ShapeObject::Group(_))),
            can_order: editable && can_order(control),
            can_caption: editable && can_caption(control),
            can_delete: editable && can_delete(control),
            caption,
            is_chart: chart_index(core, address).is_some(),
        })
    }

    /// 차트의 항목·계열과 값. 코어가 읽은 그대로 돌려준다.
    pub fn chart_data(
        &self,
        revision: u64,
        object: NativeObjectAddress,
    ) -> Result<Value, NativeHostError> {
        self.check_revision(revision)?;
        let core = self.document();
        let chart =
            chart_index(core, object).ok_or_else(|| invalid("the object is not a chart"))?;
        let data = core.get_chart_data_by_index_native(chart)?;
        serde_json::from_str(&data).map_err(|_| invalid("invalid chart data"))
    }
}

impl NativeEditor {
    /// 결과의 주소는 묶은 개체다. 다른 편집은 개체 주소를 바꾸지 않는다.
    pub(super) fn arrange_objects(
        &mut self,
        revision: u64,
        action: NativeObjectArrangeAction,
    ) -> Result<(NativeEditOutcome, Option<NativeObjectAddress>), NativeHostError> {
        use NativeObjectArrangeAction as Action;

        self.check_edit_ready(revision)?;
        match action {
            Action::Group { objects } => self.group_objects(revision, objects),
            Action::Ungroup { object } => {
                let core = self.session().document();
                let control = editable_control(core, object)?;
                if !matches!(control, Control::Shape(shape) if matches!(**shape, ShapeObject::Group(_)))
                {
                    return Err(invalid("the object is not a group"));
                }
                let (section, paragraph, control) = object.indices();
                let caret = self.body_caret(object);
                self.edit_explicit_ranges_transaction(revision, |core| {
                    core.ungroup_shape_native(section, paragraph, control)?;
                    caret_or_near(core, caret, object)
                })
                .map(|outcome| (outcome, None))
            }
            Action::Order { object, to } => {
                let core = self.session().document();
                if !can_order(editable_control(core, object)?) {
                    return Err(NativeHostError::Unsupported(
                        "only shapes and floating equations have an order".into(),
                    ));
                }
                let (section, paragraph, control) = object.indices();
                let operation = match to {
                    NativeObjectOrder::Front => "front",
                    NativeObjectOrder::Back => "back",
                    NativeObjectOrder::Forward => "forward",
                    NativeObjectOrder::Backward => "backward",
                };
                let retained = self.selection().clone();
                self.edit_if_changed(revision, |core| {
                    let result =
                        core.change_shape_z_order_native(section, paragraph, control, operation)?;
                    // 이미 끝에 있으면 코어가 바꾼 목록을 주지 않는다.
                    let result: Value =
                        serde_json::from_str(&result).map_err(|_| invalid("invalid order"))?;
                    let moved = result["moves"]
                        .as_array()
                        .is_some_and(|moves| !moves.is_empty());
                    Ok(moved.then_some(retained))
                })
                .map(|outcome| (outcome, None))
            }
            Action::SetCaption { object, layout } => self
                .set_caption(revision, object, layout)
                .map(|outcome| (outcome, None)),
            Action::RemoveCaption { object } => self
                .remove_caption(revision, object)
                .map(|outcome| (outcome, None)),
            Action::Delete { object } => self
                .delete_object(revision, object)
                .map(|outcome| (outcome, None)),
            Action::SetChartData { object, data } => self
                .set_chart_data(revision, object, data)
                .map(|outcome| (outcome, None)),
        }
    }

    fn group_objects(
        &mut self,
        revision: u64,
        objects: Vec<NativeObjectAddress>,
    ) -> Result<(NativeEditOutcome, Option<NativeObjectAddress>), NativeHostError> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Grouped {
            para_idx: u32,
            control_idx: u32,
        }

        if objects.len() < 2 {
            return Err(invalid("grouping needs at least two objects"));
        }
        if objects.len() > MAX_GROUP_OBJECTS {
            return Err(NativeHostError::LimitExceeded(format!(
                "at most {MAX_GROUP_OBJECTS} objects can be grouped at once"
            )));
        }
        let section = objects[0].section;
        let core = self.session().document();
        let mut targets = Vec::with_capacity(objects.len());
        for &object in &objects {
            if object.section != section {
                return Err(invalid("grouped objects must be in one section"));
            }
            editable_control(core, object)?;
            let (_, paragraph, control) = object.indices();
            targets.push((paragraph, control));
        }
        let mut grouped = None;
        let caret = self.body_caret(objects[0]);
        let outcome = self.edit_explicit_ranges_transaction(revision, |core| {
            let result = core.group_shapes_native(section as usize, &targets)?;
            let result: Grouped =
                serde_json::from_str(&result).map_err(|_| invalid("invalid group result"))?;
            let address = NativeObjectAddress {
                section,
                paragraph: result.para_idx,
                control: result.control_idx,
            };
            let caret = caret_or_near(core, caret, address)?;
            grouped = Some(address);
            Ok(caret)
        })?;
        Ok((outcome, grouped))
    }

    /// 묶거나 풀면 컨트롤 번호가 바뀌므로, 본문에 있던 커서만 그대로 쓴다.
    fn body_caret(&self, object: NativeObjectAddress) -> Option<NativeTextSelection> {
        let selection = self.selection();
        let elsewhere = |position: &NativeTextPosition| {
            position.cell_path.is_empty()
                || (position.section, position.paragraph) != (object.section, object.paragraph)
        };
        (elsewhere(&selection.anchor) && elsewhere(&selection.focus)).then(|| selection.clone())
    }

    fn set_caption(
        &mut self,
        revision: u64,
        object: NativeObjectAddress,
        layout: Option<NativeCaptionLayout>,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let core = self.session().document();
        let control = editable_control(core, object)?;
        if !can_caption(control) {
            return Err(NativeHostError::Unsupported(
                "this object cannot have a caption".into(),
            ));
        }
        let current = object_caption(control);
        let changed = match (current, layout) {
            (Some(caption), Some(layout)) => caption_layout(caption) != layout,
            (Some(_), None) => false,
            (None, _) => true,
        };
        let table = matches!(control, Control::Table(_));
        if !changed {
            let end = caption_end(core, object)?;
            return self.set_selection(revision, end);
        }
        self.edit_explicit_ranges_transaction(revision, |core| {
            write_caption(core, object, table, true, layout)?;
            caption_end(core, object)
        })
    }

    fn remove_caption(
        &mut self,
        revision: u64,
        object: NativeObjectAddress,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let core = self.session().document();
        let control = editable_control(core, object)?;
        if object_caption(control).is_none() {
            return Ok(self.outcome(false, false));
        }
        let table = matches!(control, Control::Table(_));
        let retained = self.selection().clone();
        self.edit_explicit_ranges_transaction(revision, |core| {
            write_caption(core, object, table, false, None)?;
            caret_or_near(core, Some(retained), object)
        })
    }

    fn delete_object(
        &mut self,
        revision: u64,
        object: NativeObjectAddress,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let core = self.session().document();
        let control = editable_control(core, object)?;
        if !can_delete(control) {
            return Err(NativeHostError::Unsupported(
                "this object is locked, holds a locked object, or is not a drawing".into(),
            ));
        }
        let picture = matches!(control, Control::Picture(_));
        let position = owner(object);
        let host = core.native_text_paragraph(&position)?;
        let (section, paragraph, index) = object.indices();
        let caret = object_start(host, position, index)?;
        self.edit_explicit_ranges_transaction(revision, |core| {
            if picture {
                core.delete_picture_control_native(section, paragraph, index)?;
            } else {
                core.delete_control_native(section, paragraph, index)?;
            }
            selection_after_delete(core, caret)
        })
    }

    fn set_chart_data(
        &mut self,
        revision: u64,
        object: NativeObjectAddress,
        data: NativeChartData,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        #[derive(Deserialize)]
        struct Applied {
            ok: bool,
            #[serde(default)]
            invalid: Vec<Refusal>,
        }
        #[derive(Deserialize)]
        struct Refusal {
            #[serde(default)]
            reason: String,
            #[serde(default)]
            message: String,
        }

        if let Some(labels) = &data.labels {
            if data
                .series
                .iter()
                .any(|series| series.values.len() != labels.len())
            {
                return Err(invalid("every chart series needs one value for each label"));
            }
        }
        let core = self.session().document();
        editable_control(core, object)?;
        let before = self.session().chart_data(revision, object)?;
        let chart =
            chart_index(core, object).ok_or_else(|| invalid("the object is not a chart"))?;
        // 행·열 수나 이름이 바뀌면 구조 편집이라고 알려야 코어가 받는다.
        let current = before["series"].as_array().map_or(&[][..], Vec::as_slice);
        let structure = data.labels.is_some()
            || current.len() != data.series.len()
            || current.iter().zip(&data.series).any(|(old, new)| {
                old["values"].as_array().map_or(0, Vec::len) != new.values.len()
                    || new
                        .name
                        .as_deref()
                        .is_some_and(|name| old["name"].as_str().unwrap_or_default() != name)
            });
        let mut edits = serde_json::to_value(&data).map_err(|_| invalid("invalid chart data"))?;
        edits["structure"] = Value::Bool(structure);
        let edits = edits.to_string();
        if edits.len() > MAX_CHART_EDIT_BYTES {
            return Err(NativeHostError::LimitExceeded(
                "the chart data is too large".into(),
            ));
        }
        let retained = self.selection().clone();
        self.edit_if_changed(revision, |core| {
            let result = core.set_chart_data_by_index_native(chart, &edits)?;
            let result: Applied =
                serde_json::from_str(&result).map_err(|_| invalid("invalid chart edit result"))?;
            if !result.ok {
                let refusal = result.invalid.into_iter().next();
                return Err(NativeHostError::InvalidArgument(refusal.map_or_else(
                    || "the chart data was refused".into(),
                    |refusal| {
                        if refusal.message.is_empty() {
                            refusal.reason
                        } else {
                            refusal.message
                        }
                    },
                )));
            }
            let after = core.get_chart_data_by_index_native(chart)?;
            let after: Value =
                serde_json::from_str(&after).map_err(|_| invalid("invalid chart data"))?;
            Ok((after != before).then_some(retained))
        })
    }
}

fn write_caption(
    core: &mut DocumentCore,
    object: NativeObjectAddress,
    table: bool,
    present: bool,
    layout: Option<NativeCaptionLayout>,
) -> Result<(), NativeHostError> {
    let mut properties = Map::new();
    properties.insert("hasCaption".into(), present.into());
    if let Some(layout) = layout {
        // 표는 숫자로, 그림과 도형은 이름으로 받는다.
        let (side, align) = if table {
            (json!(layout.side as u8), json!(layout.align as u8))
        } else {
            (
                json!(format!("{:?}", layout.side)),
                json!(format!("{:?}", layout.align)),
            )
        };
        properties.insert("captionDirection".into(), side);
        properties.insert("captionVertAlign".into(), align);
        properties.insert("captionWidth".into(), layout.width.into());
        properties.insert("captionSpacing".into(), layout.spacing.into());
    }
    let properties = Value::Object(properties).to_string();
    let (section, paragraph, control) = object.indices();
    let shape = matches!(resolve(core, object)?.0, Control::Shape(shape)
        if !matches!(**shape, ShapeObject::Picture(_)));
    if table {
        core.set_table_properties_native(section, paragraph, control, &properties)?;
    } else if shape {
        core.set_shape_properties_native(section, paragraph, control, &properties)?;
    } else {
        core.set_picture_properties_native(section, paragraph, control, &properties)?;
    }
    Ok(())
}

/// 앞뒤 순서는 도형과 떠 있는 수식끼리 바꾼다.
fn can_order(control: &Control) -> bool {
    match control {
        Control::Shape(_) => true,
        Control::Equation(equation) => !equation.common.treat_as_char,
        _ => false,
    }
}

fn can_delete(control: &Control) -> bool {
    matches!(
        control,
        Control::Picture(_) | Control::Shape(_) | Control::Equation(_)
    ) && can_delete_control(control)
}

/// 묶은 개체에는 코어가 캡션을 만들지 않는다.
fn can_caption(control: &Control) -> bool {
    match control {
        Control::Table(_) | Control::Picture(_) => true,
        Control::Shape(shape) => !matches!(**shape, ShapeObject::Group(_)),
        _ => false,
    }
}

fn object_caption(control: &Control) -> Option<&Caption> {
    match control {
        Control::Table(table) => table.caption.as_ref(),
        Control::Picture(picture) => picture.caption.as_ref(),
        Control::Shape(shape) => DocumentCore::shape_caption_ref(shape),
        _ => None,
    }
}

fn caption_layout(caption: &Caption) -> NativeCaptionLayout {
    NativeCaptionLayout {
        side: match caption.direction {
            CaptionDirection::Left => NativeCaptionSide::Left,
            CaptionDirection::Right => NativeCaptionSide::Right,
            CaptionDirection::Top => NativeCaptionSide::Top,
            CaptionDirection::Bottom => NativeCaptionSide::Bottom,
        },
        align: match caption.vert_align {
            CaptionVertAlign::Top => NativeCaptionAlign::Top,
            CaptionVertAlign::Center => NativeCaptionAlign::Center,
            CaptionVertAlign::Bottom => NativeCaptionAlign::Bottom,
        },
        width: caption.width,
        spacing: caption.spacing,
    }
}

/// 캡션 문단의 주소. 표와 도형은 셀 번호 65534, 그림은 0이다.
fn caption_position(
    object: NativeObjectAddress,
    control: &Control,
    paragraph: usize,
) -> Result<NativeTextPosition, NativeHostError> {
    let mut position = owner(object);
    position.cell_path.push(NativeCellPathEntry {
        control: object.control,
        cell: if matches!(control, Control::Picture(_)) {
            0
        } else {
            TABLE_CAPTION_CELL_SENTINEL as u32
        },
        paragraph: paragraph
            .try_into()
            .map_err(|_| invalid("caption paragraph is out of range"))?,
    });
    Ok(position)
}

fn caption_end(
    core: &DocumentCore,
    object: NativeObjectAddress,
) -> Result<NativeTextSelection, NativeHostError> {
    let (control, _) = resolve(core, object)?;
    let caption = object_caption(control).ok_or_else(|| invalid("the caption was not created"))?;
    let last = caption
        .paragraphs
        .len()
        .checked_sub(1)
        .ok_or_else(|| invalid("the caption has no paragraph"))?;
    let mut position = caption_position(object, control, last)?;
    position.scalar_offset = caption.paragraphs[last]
        .text
        .chars()
        .count()
        .try_into()
        .map_err(|_| invalid("the caption is too long"))?;
    // 글 끝에 있는 번호 같은 개체의 뒤에 선다.
    position.inline_affinity = core.native_inline_slots(&position)?;
    Ok(NativeTextSelection {
        anchor: position.clone(),
        focus: position,
    })
}

fn caret_or_near(
    core: &mut DocumentCore,
    caret: Option<NativeTextSelection>,
    object: NativeObjectAddress,
) -> Result<NativeTextSelection, NativeHostError> {
    match caret {
        Some(caret) if NativeEditor::validate_selection(core, &caret).is_ok() => Ok(caret),
        _ => selection_after_delete(core, owner(object)),
    }
}

fn owner(object: NativeObjectAddress) -> NativeTextPosition {
    NativeTextPosition {
        section: object.section,
        paragraph: object.paragraph,
        scalar_offset: 0,
        cell_path: Vec::new(),
        inline_affinity: 0,
    }
}

/// 차트 목록에서 이 개체의 번호.
fn chart_index(core: &DocumentCore, object: NativeObjectAddress) -> Option<usize> {
    crate::document_core::queries::chart_extract::collect_charts(core.document())
        .into_iter()
        .find(|chart| {
            chart.is_top_level()
                && (chart.section, chart.paragraph, chart.control) == object.indices()
        })
        .map(|chart| chart.index)
}

fn resolve<'a>(
    core: &'a DocumentCore,
    object: NativeObjectAddress,
) -> Result<(&'a Control, bool), NativeHostError> {
    let position = owner(object);
    let control = object
        .resolve(core)
        .ok_or_else(|| invalid("the object address is outside the document"))?;
    let locked = match control {
        Control::Table(table) => table.common.locked,
        Control::Picture(picture) => picture.common.locked,
        Control::Shape(shape) => shape.common().locked,
        Control::Equation(equation) => equation.common.locked,
        _ => return Err(invalid("the address does not identify an object")),
    };
    let editable = !locked && core.native_editable_text_paragraph(&position).is_ok();
    Ok((control, editable))
}

fn editable_control<'a>(
    core: &'a DocumentCore,
    object: NativeObjectAddress,
) -> Result<&'a Control, NativeHostError> {
    let (control, editable) = resolve(core, object)?;
    if !editable {
        return Err(NativeHostError::Unsupported(
            "the object or the text around it is locked".into(),
        ));
    }
    Ok(control)
}

fn invalid(message: &str) -> NativeHostError {
    NativeHostError::InvalidArgument(message.into())
}
