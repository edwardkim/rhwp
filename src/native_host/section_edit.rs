//! 구역 설정과 각주·미주 모양.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::editor::{NativeEditOutcome, NativeEditor};
use super::{NativeDocumentSession, NativeHostError};

const SECTION_KEYS: [&str; 17] = [
    "pageNum",
    "pageNumType",
    "pictureNum",
    "tableNum",
    "equationNum",
    "columnSpacing",
    "defaultTabSpacing",
    "hideHeader",
    "hideFooter",
    "hideMasterPage",
    "hideBorder",
    "hideFill",
    "hideEmptyLine",
    "outlineNumberingId",
    "lineGrid",
    "charGrid",
    "wonggojiFormat",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NativeSectionAction {
    /// 구역의 시작 번호·감추기·격자를 바꾼다. `section`이 없으면 문서 전체다.
    SetSection {
        #[serde(default)]
        section: Option<u32>,
        properties: Map<String, Value>,
    },
    /// 구역의 각주나 미주 모양을 바꾼다. `section`이 없으면 문서 전체다.
    SetNoteShape {
        #[serde(default)]
        section: Option<u32>,
        endnote: bool,
        properties: Map<String, Value>,
    },
}

impl NativeDocumentSession {
    pub fn section_settings(
        &self,
        revision: u64,
        section: u32,
    ) -> Result<Map<String, Value>, NativeHostError> {
        self.check_revision(revision)?;
        decode(
            self.document()
                .get_section_def_native(self.checked_section(section)?)?,
        )
    }

    pub fn note_shape(
        &self,
        revision: u64,
        section: u32,
        endnote: bool,
    ) -> Result<Map<String, Value>, NativeHostError> {
        self.check_revision(revision)?;
        let core = self.document();
        let section = self.checked_section(section)?;
        let mut shape = decode(if endnote {
            core.get_endnote_shape_native(section)?
        } else {
            core.get_footnote_shape_native(section)?
        })?;
        shape.remove("ok");
        Ok(shape)
    }

    fn checked_section(&self, section: u32) -> Result<usize, NativeHostError> {
        let section = section as usize;
        if section < self.document().document().sections.len() {
            return Ok(section);
        }
        Err(invalid("the section is outside the document"))
    }
}

impl NativeEditor {
    pub(super) fn edit_section(
        &mut self,
        revision: u64,
        action: NativeSectionAction,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.check_edit_ready(revision)?;
        let retained = self.selection().clone();
        let (NativeSectionAction::SetSection { section, .. }
        | NativeSectionAction::SetNoteShape { section, .. }) = &action;
        let targets: Vec<u32> = match section {
            Some(section) => vec![*section],
            None => (0..self.session().document().document().sections.len() as u32).collect(),
        };
        match action {
            NativeSectionAction::SetSection {
                section,
                properties,
            } => {
                let mut changed = false;
                for target in &targets {
                    let current = self.session().section_settings(revision, *target)?;
                    for (key, value) in &properties {
                        check_section_value(key, value)?;
                        changed |= current.get(key) != Some(value);
                    }
                }
                if !changed {
                    return Ok(self.outcome(false, false));
                }
                let properties = Value::Object(properties).to_string();
                self.edit_explicit_ranges_transaction(revision, |core| {
                    match section {
                        Some(section) => core.set_section_def_native(section as usize, &properties),
                        None => core.set_section_def_all_native(&properties),
                    }?;
                    Ok(retained)
                })
            }
            NativeSectionAction::SetNoteShape {
                endnote,
                properties,
                ..
            } => {
                let mut changed = false;
                for target in &targets {
                    let current = self.session().note_shape(revision, *target, endnote)?;
                    for (key, value) in &properties {
                        let Some(old) = current.get(key) else {
                            return Err(invalid("unknown note shape property"));
                        };
                        // 코어의 미주 쪽은 읽지 못한 값을 조용히 건너뛴다.
                        if std::mem::discriminant(old) != std::mem::discriminant(value) {
                            return Err(invalid("invalid note shape value"));
                        }
                        changed |= old != value;
                    }
                }
                if !changed {
                    return Ok(self.outcome(false, false));
                }
                let properties = Value::Object(properties).to_string();
                self.edit_explicit_ranges_transaction(revision, |core| {
                    for target in targets {
                        if endnote {
                            core.apply_endnote_shape_native(target as usize, &properties)?;
                        } else {
                            core.apply_footnote_shape_native(target as usize, &properties)?;
                        }
                    }
                    Ok(retained)
                })
            }
        }
    }
}

/// 코어는 읽지 못한 값을 조용히 건너뛰므로 먼저 거른다.
fn check_section_value(key: &str, value: &Value) -> Result<(), NativeHostError> {
    let number = |low: i64, high: i64| {
        value
            .as_i64()
            .is_some_and(|number| (low..=high).contains(&number))
    };
    let valid = SECTION_KEYS.contains(&key)
        && match key {
            "pageNumType" => number(0, 2),
            "columnSpacing" | "lineGrid" | "charGrid" => number(0, i16::MAX.into()),
            "defaultTabSpacing" => number(0, i32::MAX.into()),
            "pageNum" | "pictureNum" | "tableNum" | "equationNum" | "outlineNumberingId" => {
                number(0, u16::MAX.into())
            }
            _ => value.is_boolean(),
        };
    if valid {
        return Ok(());
    }
    Err(NativeHostError::InvalidArgument(format!(
        "invalid section property {key}"
    )))
}

fn decode(value: String) -> Result<Map<String, Value>, NativeHostError> {
    serde_json::from_str(&value).map_err(|_| invalid("invalid section settings"))
}

fn invalid(message: &str) -> NativeHostError {
    NativeHostError::InvalidArgument(message.into())
}
