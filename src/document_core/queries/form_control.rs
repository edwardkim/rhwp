//! 보조 기술과 키보드가 양식 개체를 다루는 데 필요한 상태와 값 변경.
//!
//! 주소는 본문 문단에서 셀·글상자를 따라 내려가는 전체 경로다. 마우스용 `form_query`의
//! 주소와 달리 중첩 표 안의 개체도 가리킨다.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::form_action::FormAddress;
use super::form_query::form_items;
use crate::document_core::helpers::{form_hosts, FormArea};
use crate::document_core::DocumentCore;
use crate::error::HwpError;
use crate::model::control::{Control, FormObject, FormType};
use crate::model::document::{Document, Section};
use crate::model::paragraph::Paragraph;
use crate::renderer::render_tree::FormObjectNode;

/// 양식 개체 하나에 넣을 수 있는 글의 상한(UTF-8 바이트).
pub const MAX_FORM_TEXT_BYTES: usize = 65_536;
/// 문서 전체를 훑을 때의 상한.
const MAX_FORM_CONTROLS: usize = 4_096;
const MAX_FORM_PARAGRAPHS: usize = 100_000;
const MAX_FORM_DEPTH: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FormControlType {
    PushButton,
    CheckBox,
    ComboBox,
    RadioButton,
    Edit,
}

impl From<FormType> for FormControlType {
    fn from(value: FormType) -> Self {
        match value {
            FormType::PushButton => Self::PushButton,
            FormType::CheckBox => Self::CheckBox,
            FormType::ComboBox => Self::ComboBox,
            FormType::RadioButton => Self::RadioButton,
            FormType::Edit => Self::Edit,
        }
    }
}

/// 화면에 보이는 양식 개체의 상태. 암호 입력 상자의 원문은 담지 않는다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FormControlState {
    #[serde(rename = "type")]
    pub kind: FormControlType,
    /// 선택 상자·라디오 단추의 값. 0 해제, 1 선택, 2 중간.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<i32>,
    /// 목록 상자·입력 상자에 보이는 글.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    pub enabled: bool,
    pub read_only: bool,
    pub password: bool,
    pub multi_line: bool,
    /// 목록 상자에서 고를 수 있는 항목.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<String>,
}

/// 양식 개체 값의 변경. 종류에 맞는 하나만 준다.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FormControlChange {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// 실제로 바뀐 개체와 앞뒤 값. 라디오 단추는 함께 해제된 단추도 담는다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FormControlDelta {
    pub address: FormAddress,
    pub before: FormControlChange,
    pub after: FormControlChange,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FormControlEntry {
    pub address: FormAddress,
    #[serde(rename = "type")]
    pub kind: FormControlType,
    /// 편집 위치와 같은 축에서 개체가 놓인 자리.
    pub char_offset: usize,
    pub enabled: bool,
    /// Tab으로 이동할 때 멈추는 개체인지.
    pub tab_stop: bool,
    /// 표의 칸이 아니라 글상자 안에 바로 놓였는지.
    pub in_text_box: bool,
    /// 머리말·꼬리말·바탕쪽·각주·미주에 놓였는지. 본문 캐럿을 둘 자리가 없다.
    pub outside_body: bool,
    /// 이름을 붙인 라디오 단추 묶음.
    #[serde(skip)]
    group: Option<String>,
}

fn invalid(message: &str) -> HwpError {
    HwpError::InvalidField(format!("FORM_CONTROL_INVALID: {message}"))
}

fn flag(form: &FormObject, name: &str) -> Option<bool> {
    let value = form.properties.get(name)?;
    Some(value != "0" && !value.eq_ignore_ascii_case("false") && !value.is_empty())
}

/// 고를 때 서로 해제되는 라디오 단추의 묶음 이름.
fn radio_group(form: &FormObject) -> &str {
    ["RadioGroupName", "GroupName"]
        .iter()
        .filter_map(|name| form.properties.get(*name))
        .find(|name| !name.is_empty())
        .map_or("", String::as_str)
}

impl FormControlState {
    pub(crate) fn new(document: &Document, form: &FormObject) -> Self {
        let password = form.form_type == FormType::Edit
            && form
                .properties
                .get("PasswordChar")
                .is_some_and(|value| !value.is_empty());
        let selectable = matches!(form.form_type, FormType::CheckBox | FormType::RadioButton);
        let text = match form.form_type {
            // 여러 줄 입력도 화면은 첫 줄만 그리지만 값은 전체다. 암호는 가린 글만 전달한다.
            FormType::Edit if !password => Some(form.text.clone()),
            FormType::Edit | FormType::ComboBox => {
                Some(FormObjectNode::form_display_text(form).unwrap_or_else(|| form.text.clone()))
            }
            _ => None,
        };
        Self {
            kind: form.form_type.into(),
            value: selectable.then_some(form.value),
            text,
            enabled: form.enabled,
            read_only: form.form_type == FormType::Edit && flag(form, "ReadOnly") == Some(true),
            password,
            multi_line: form.form_type == FormType::Edit && flag(form, "MultiLine") == Some(true),
            items: if form.form_type == FormType::ComboBox {
                form_items(document, form)
            } else {
                Vec::new()
            },
        }
    }

    pub(crate) fn text_bytes(&self) -> usize {
        self.text.as_ref().map_or(0, String::len)
            + self.items.iter().map(String::len).sum::<usize>()
    }
}

/// 문서 순서로 양식 개체를 방문한다. 한도를 넘으면 오류다.
fn walk(
    section: &Section,
    paragraph: &Paragraph,
    address: &mut FormAddress,
    visited: &mut usize,
    out: &mut Vec<FormControlEntry>,
    (in_text_box, outside_body): (bool, bool),
) -> Result<(), HwpError> {
    *visited += 1;
    if *visited > MAX_FORM_PARAGRAPHS || address.cell_path.len() > MAX_FORM_DEPTH {
        return Err(invalid("too many paragraphs"));
    }
    for (index, control) in paragraph.controls.iter().enumerate() {
        match control {
            Control::Form(form) => {
                if out.len() == MAX_FORM_CONTROLS {
                    return Err(invalid("too many form controls"));
                }
                out.push(FormControlEntry {
                    address: FormAddress {
                        control: index,
                        ..address.clone()
                    },
                    kind: form.form_type.into(),
                    char_offset: paragraph
                        .control_edit_positions()
                        .get(index)
                        .copied()
                        .unwrap_or(0),
                    enabled: form.enabled,
                    tab_stop: flag(form, "TabStop") != Some(false),
                    in_text_box,
                    outside_body,
                    group: (form.form_type == FormType::RadioButton)
                        .then(|| radio_group(form))
                        .filter(|name| !name.is_empty())
                        .map(str::to_owned),
                });
            }
            _ => {
                for (cell, area, paragraphs) in form_hosts(section, control) {
                    let inside = (
                        area == FormArea::TextBox,
                        outside_body || area == FormArea::Outside,
                    );
                    for (at, child) in paragraphs.iter().enumerate() {
                        address.cell_path.push((index, cell, at));
                        walk(section, child, address, visited, out, inside)?;
                        address.cell_path.pop();
                    }
                }
            }
        }
    }
    Ok(())
}

impl DocumentCore {
    /// 문서의 양식 개체를 읽는 순서로 나열한다.
    pub fn form_controls_native(&self) -> Result<Vec<FormControlEntry>, HwpError> {
        let mut entries = Vec::new();
        let mut visited = 0;
        for (section, data) in self.document.sections.iter().enumerate() {
            for (para, paragraph) in data.paragraphs.iter().enumerate() {
                let mut address = FormAddress {
                    section,
                    para,
                    control: 0,
                    cell_path: Vec::new(),
                };
                walk(
                    data,
                    paragraph,
                    &mut address,
                    &mut visited,
                    &mut entries,
                    (false, false),
                )?;
            }
        }
        Ok(entries)
    }

    fn form_paragraph(&self, address: &FormAddress) -> Result<&Paragraph, HwpError> {
        if address.cell_path.len() > MAX_FORM_DEPTH {
            return Err(invalid("address is too deep"));
        }
        if address.cell_path.is_empty() {
            return self
                .document
                .sections
                .get(address.section)
                .and_then(|section| section.paragraphs.get(address.para))
                .ok_or_else(|| invalid("paragraph not found"));
        }
        self.resolve_paragraph_by_path(address.section, address.para, &address.cell_path)
    }

    /// 양식을 고칠 문단. 바탕쪽은 구역 정의의 바탕쪽을 고치고 `finish_form_edits`이 사본을 맞춘다.
    pub(super) fn form_paragraph_mut(
        &mut self,
        address: &FormAddress,
    ) -> Result<&mut Paragraph, HwpError> {
        self.form_paragraph(address)?;
        let (section, para) = (address.section, address.para);
        let Some((&(control, cell, at), inner)) = address.cell_path.split_first() else {
            return Ok(&mut self.document.sections[section].paragraphs[para]);
        };
        let host = &self.document.sections[section].paragraphs[para].controls[control];
        if !matches!(host, Control::SectionDef(_)) {
            return self.get_cell_paragraph_mut_by_path(section, para, &address.cell_path);
        }
        let paragraph = &mut self.master_page_mut(section, cell)?.paragraphs[at];
        let Some(&(.., at)) = inner.last() else {
            return Ok(paragraph);
        };
        Ok(&mut Self::paragraphs_mut_below(paragraph, inner)?[at])
    }

    /// 양식을 고친 구역들의 저장 원본과 조판을 맞춘다.
    pub(super) fn finish_form_edits(&mut self, edited: &[FormAddress]) {
        let sections: BTreeSet<_> = edited.iter().map(|address| address.section).collect();
        for section in sections {
            let on_master = |address: &&FormAddress| {
                let data = &self.document.sections[address.section];
                let host = (address.cell_path.first())
                    .and_then(|step| data.paragraphs[address.para].controls.get(step.0));
                address.section == section && matches!(host, Some(Control::SectionDef(_)))
            };
            if edited.iter().any(|address| on_master(&address)) {
                self.sync_section_def_controls_from_section(section);
            }
            // 원본 스트림을 남기면 저장할 때 바뀐 값이 사라진다.
            self.document.sections[section].raw_stream = None;
            self.recompose_section(section);
        }
    }

    fn form_at(&self, address: &FormAddress) -> Result<&FormObject, HwpError> {
        match self.form_paragraph(address)?.controls.get(address.control) {
            Some(Control::Form(form)) => Ok(form),
            _ => Err(invalid("not a form control")),
        }
    }

    pub fn form_control_state_native(
        &self,
        address: &FormAddress,
    ) -> Result<FormControlState, HwpError> {
        Ok(FormControlState::new(
            &self.document,
            self.form_at(address)?,
        ))
    }

    /// 묶음 `group`의 단추들. 고르는 단추 자신도 들어 있을 수 있다.
    fn radio_peers(
        &self,
        address: &FormAddress,
        group: &str,
    ) -> Result<Vec<FormAddress>, HwpError> {
        if !group.is_empty() {
            return Ok(self
                .form_controls_native()?
                .into_iter()
                .filter(|entry| entry.group.as_deref() == Some(group))
                .map(|entry| entry.address)
                .collect());
        }
        let controls = self.form_paragraph(address)?.controls.iter().enumerate();
        Ok(controls
            .filter(|(_, control)| {
                matches!(control, Control::Form(peer)
                    if peer.form_type == FormType::RadioButton && radio_group(peer).is_empty())
            })
            .map(|(control, _)| FormAddress {
                control,
                ..address.clone()
            })
            .collect())
    }

    /// 사용자가 할 수 있는 조작인지 확인하고, 적용하면 바뀔 값을 돌려준다. 문서는 그대로다.
    ///
    /// 라디오 단추는 같은 묶음에서 선택된 단추를 함께 해제한다. 이름이 있는 묶음은 문서
    /// 전체에서, 이름이 없는 단추는 같은 문단에서 찾는다.
    pub fn plan_form_control_native(
        &self,
        address: &FormAddress,
        change: &FormControlChange,
    ) -> Result<Vec<FormControlDelta>, HwpError> {
        let form = self.form_at(address)?;
        let state = FormControlState::new(&self.document, form);
        if !state.enabled || state.read_only {
            return Err(invalid("form control is disabled or read-only"));
        }
        let delta = |address: &FormAddress, before, after| FormControlDelta {
            address: address.clone(),
            before,
            after,
        };
        let number = |value| FormControlChange {
            value: Some(value),
            text: None,
        };
        let mut deltas = Vec::new();
        match (form.form_type, change.value, &change.text) {
            (FormType::CheckBox, Some(value), None) if (0..=2).contains(&value) => {
                deltas.push(delta(address, number(form.value), number(value)));
            }
            (FormType::RadioButton, Some(1), None) => {
                for peer in self.radio_peers(address, radio_group(form))? {
                    let value = self.form_at(&peer)?.value;
                    if value != 0 && peer != *address {
                        deltas.push(delta(&peer, number(value), number(0)));
                    }
                }
                deltas.push(delta(address, number(form.value), number(1)));
            }
            (FormType::ComboBox | FormType::Edit, None, Some(text)) => {
                if text.len() > MAX_FORM_TEXT_BYTES || text.contains('\0') {
                    return Err(invalid("form text is too long or not text"));
                }
                if form.form_type == FormType::ComboBox
                    && flag(form, "EditEnable") == Some(false)
                    && !state.items.is_empty()
                    && !state.items.contains(text)
                {
                    return Err(invalid("text is not one of the items"));
                }
                let own = |text: &String| FormControlChange {
                    value: None,
                    text: Some(text.clone()),
                };
                deltas.push(delta(address, own(&form.text), own(text)));
            }
            _ => return Err(invalid("change does not match the form control")),
        }
        deltas.retain(|delta| delta.before != delta.after);
        Ok(deltas)
    }

    /// 확인을 마친 값을 그대로 적용한다. 되돌리기와 다시 실행도 이 경로를 쓴다.
    pub fn apply_form_control_values_native<'a>(
        &mut self,
        values: impl IntoIterator<Item = (&'a FormAddress, &'a FormControlChange)>,
    ) -> Result<(), HwpError> {
        let values: Vec<_> = values.into_iter().collect();
        for (address, _) in &values {
            self.form_at(address)?;
        }
        let mut edited = Vec::new();
        for (address, change) in values {
            let paragraph = self.form_paragraph_mut(address)?;
            if let Some(Control::Form(form)) = paragraph.controls.get_mut(address.control) {
                if let Some(value) = change.value {
                    form.value = value;
                }
                if let Some(text) = &change.text {
                    form.text.clone_from(text);
                }
                edited.push(address.clone());
            }
        }
        self.finish_form_edits(&edited);
        Ok(())
    }
}
