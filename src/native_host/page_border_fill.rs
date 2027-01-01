//! Section page borders and backgrounds use the same border definitions as Studio.
//! Partial edits must retain imported fills, unexposed flags and untouched line styles.

use serde::Serialize;
use serde_json::{Map, Value};

use super::commands::{border_edge, color, integer, property_bytes};
use super::editor::{NativeEditOutcome, NativeEditor};
use super::{NativeDocumentSession, NativeHostError};
use crate::document_core::native_interaction::NativeTextPosition;
use crate::{DocumentCore, HwpError};

type Properties = Map<String, Value>;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativePageBorderFill {
    pub section: u32,
    pub start_position: Option<NativeTextPosition>,
    pub properties: Properties,
}

impl NativePageBorderFill {
    pub(crate) fn retained_bytes(&self) -> usize {
        // page_setup only returns body positions with an empty cell path.
        property_bytes(&self.properties)
    }
}

fn read(core: &DocumentCore, section: u32) -> Result<Properties, NativeHostError> {
    if section as usize >= core.document().sections.len() {
        return Err(NativeHostError::InvalidArgument(
            "section index out of range".into(),
        ));
    }
    let json = core.get_page_border_fill_native(section as usize)?;
    let mut settings: Properties = serde_json::from_str(&json)
        .map_err(|e| NativeHostError::Core(HwpError::RenderError(e.to_string())))?;
    let definition = &core.document().sections[section as usize].section_def;
    settings.insert(
        "firstPageBorder".into(),
        definition.first_page_border.into(),
    );
    settings.insert("firstPageFill".into(), definition.first_page_fill.into());
    Ok(settings)
}

impl NativeDocumentSession {
    pub fn page_border_fill(
        &self,
        revision: u64,
        page: u32,
    ) -> Result<NativePageBorderFill, NativeHostError> {
        let setup = self.page_setup(revision, Some(page), None)?;
        Ok(NativePageBorderFill {
            section: setup.section,
            start_position: setup.start_position,
            properties: read(&self.core, setup.section)?,
        })
    }
}

impl NativeEditor {
    pub(super) fn set_page_border_fill(
        &mut self,
        revision: u64,
        section: u32,
        mut patch: Properties,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let current = read(&self.session().core, section)?;
        if patch.is_empty() {
            return Err(NativeHostError::InvalidArgument(
                "empty page border change".into(),
            ));
        }
        for (key, value) in &mut patch {
            let valid = match key.as_str() {
                "spacingLeft" | "spacingRight" | "spacingTop" | "spacingBottom" => {
                    integer(value, 0, 7087)
                } // 25 mm
                "basis" => matches!(value.as_str(), Some("page" | "paper")),
                "fillArea" => matches!(value.as_str(), Some("paper" | "page" | "border")),
                "hideBorder" | "hideFill" | "firstPageBorder" | "firstPageFill" => {
                    value.is_boolean()
                }
                "borderLeft" | "borderRight" | "borderTop" | "borderBottom" => border_edge(value),
                "fillType" => matches!(value.as_str(), Some("none" | "solid")),
                "fillColor" | "patternColor" => color(value),
                "patternType" => integer(value, -1, 5),
                _ => false,
            };
            if !valid {
                return Err(NativeHostError::InvalidArgument(format!(
                    "invalid page border property {key}"
                )));
            }
            // The core consumes a complete individual edge. Fill in absent edge members
            // from the actual section, including uncommon imported stroke types.
            if let Some(parts) = value.as_object_mut() {
                if let Some(old) = current.get(key).and_then(Value::as_object) {
                    for (member, previous) in old {
                        parts
                            .entry(member.clone())
                            .or_insert_with(|| previous.clone());
                    }
                }
            }
        }
        // HWPX uses one visibility token for each of border and fill.
        // A simultaneous HIDE_ALL and SHOW_FIRST cannot round-trip.
        for (hide, first) in [
            ("hideBorder", "firstPageBorder"),
            ("hideFill", "firstPageFill"),
        ] {
            let enabled = |key: &str| {
                patch
                    .get(key)
                    .or_else(|| current.get(key))
                    .and_then(Value::as_bool)
                    == Some(true)
            };
            if (patch.contains_key(hide) || patch.contains_key(first))
                && enabled(hide)
                && enabled(first)
            {
                return Err(NativeHostError::InvalidArgument(format!(
                    "{hide} and {first} conflict"
                )));
            }
        }
        let changes_solid = ["fillColor", "patternColor", "patternType"]
            .iter()
            .any(|key| patch.contains_key(*key));
        if changes_solid
            && patch
                .get("fillType")
                .or_else(|| current.get("fillType"))
                .and_then(Value::as_str)
                != Some("solid")
        {
            return Err(NativeHostError::InvalidArgument(
                "hatch and color require a solid fill".into(),
            ));
        }
        if patch
            .iter()
            .all(|(key, value)| current.get(key) == Some(value))
        {
            return Ok(self.outcome(false, false));
        }
        if changes_solid {
            patch.insert("fillType".into(), Value::from("solid"));
        }
        // Using the existing definition as the base preserves shared style resources,
        // bitmap/gradient fills, diagonal lines and attributes outside this editor.
        for key in ["borderFillId", "hideFill", "hideBorder"] {
            if let Some(value) = current.get(key) {
                patch.entry(key).or_insert_with(|| value.clone());
            }
        }
        let selection = self.selection().clone();
        let json = Value::Object(patch).to_string();
        self.edit_explicit_ranges_transaction(revision, |core| {
            core.set_page_border_fill_native(section as usize, &json)?;
            Ok(selection)
        })
    }
}
