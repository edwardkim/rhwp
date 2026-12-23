//! 스타일을 만들고 고치고 지우는 명령, 문단 번호·글머리표 모양과 번호 다시 시작.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use super::commands::text_shape::{
    prepare_shape, read_shape, scalar_spans, with_font_ids, NativeTextShape,
};
use super::commands::{with_batch, NativeCellBorderScope};
use super::editor::{NativeEditOutcome, NativeEditor};
use super::{NativeDocumentSession, NativeHostError};
use crate::document_core::native_interaction::{
    legacy_cell_path, NativeTextPosition, NativeTextSelection,
};
use crate::document_core::DocumentCore;
use crate::model::style::NumberingHead;

const MAX_STYLE_NAME_UNITS: usize = 250;
/// 문단 머리 정보 속성: 0~1 정렬, 2 번호 너비를 실제 글 너비에 맞춤, 3 자동 내어쓰기.
const USE_INST_WIDTH: u32 = 1 << 2;
const AUTO_INDENT: u32 = 1 << 3;
/// 화면이 다루는 개요·번호 수준의 수.
const LIST_LEVELS: usize = 7;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NativeStyleAction {
    /// 커서가 있는 문단의 모양에 `character`·`paragraph`를 덧붙여 새 스타일을 만든다.
    Create {
        name: String,
        #[serde(default)]
        english_name: String,
        /// 글자 스타일이면 문단 모양을 갖지 않는다.
        #[serde(default)]
        character_style: bool,
        /// 이 스타일 문단에서 Enter를 친 뒤 쓸 스타일. 없으면 새 스타일이다.
        #[serde(default)]
        next_style_id: Option<u8>,
        #[serde(default)]
        character: Map<String, Value>,
        #[serde(default)]
        paragraph: Map<String, Value>,
    },
    /// 준 값만 바꾸고, 이 스타일을 쓰는 글에도 새 모양을 입힌다.
    Update {
        id: u8,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        english_name: Option<String>,
        #[serde(default)]
        next_style_id: Option<u8>,
        #[serde(default)]
        character: Map<String, Value>,
        #[serde(default)]
        paragraph: Map<String, Value>,
    },
    /// 스타일을 지운다. 이 스타일을 쓰던 문단은 바탕글이 된다.
    Delete { id: u8 },
    /// 번호 모양을 만들거나(`id`가 없을 때) 바꾸고 `target`에 쓴다.
    DefineNumbering {
        #[serde(default)]
        id: Option<u16>,
        levels: Vec<NativeNumberingLevel>,
        #[serde(default)]
        target: NativeNumberingTarget,
    },
    /// 글머리표 모양을 만들어 고른 문단에 쓴다.
    DefineBullet { bullet: NativeBulletShape },
    /// 이미 있는 번호나 글머리표 모양을 고른 문단에 쓴다.
    ApplyList {
        bullet: bool,
        id: u16,
        #[serde(default)]
        level: Option<u8>,
    },
    /// 커서가 있는 번호 문단부터 번호를 다시 정한다.
    RestartNumbering { restart: NativeNumberingRestart },
    /// 고른 개요·번호·글머리표 문단의 수준을 하나 올리거나 내린다.
    ChangeLevel {
        /// 참이면 더 깊은 수준으로 간다.
        down: bool,
    },
    /// 그 자리의 글자·문단 모양을 기억해 둔다. 셀 안이면 셀의 모양도 기억한다.
    CopyFormat { position: NativeTextPosition },
    /// 기억해 둔 모양을 입힌다. 셀을 고르고 셀 모양이 있으면 셀 모양만 입힌다.
    PasteFormat {
        selection: NativeTextSelection,
        #[serde(default)]
        cell_block: bool,
        #[serde(default)]
        cells: Vec<u32>,
    },
}

/// 모양 복사가 기억해 둔 모양.
#[derive(Debug)]
pub(super) struct CopiedFormat {
    shape: NativeTextShape,
    list: Option<u16>,
    cell: Option<Map<String, Value>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeNumberingTarget {
    /// 고른 문단.
    #[default]
    Selection,
    /// 커서가 있는 구역의 개요 번호.
    Outline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NativeNumberingRestart {
    /// 바로 앞 번호 목록에 잇는다.
    Continue {},
    /// 그보다 앞에 있던 다른 목록에 잇는다.
    Previous {},
    New {
        start: u32,
    },
}

/// 번호 한 수준. `format`의 `^1`은 1수준 번호가 들어갈 자리다.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeNumberingLevel {
    pub format: String,
    /// 번호 모양 코드. 0은 1,2,3이고 8은 가,나,다다.
    pub number_format: u8,
    pub start: u32,
    /// 0 왼쪽, 1 가운데, 2 오른쪽.
    pub align: u8,
    pub use_inst_width: bool,
    pub auto_indent: bool,
    /// HWPUNIT.
    pub width_adjust: i16,
    /// 본문과의 간격. 글자 크기에 대한 백분율이다.
    pub text_offset: i16,
    /// 번호에만 쓰는 글자 모양. 없으면 본문을 따른다.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub char_shape: Option<Map<String, Value>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeBulletShape {
    #[serde(rename = "char")]
    pub character: String,
    pub align: u8,
    pub use_inst_width: bool,
    pub auto_indent: bool,
    pub width_adjust: i16,
    pub text_offset: i16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub char_shape: Option<Map<String, Value>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeStyle {
    pub id: usize,
    pub name: String,
    pub english_name: String,
    pub character_style: bool,
    pub next_style_id: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeNumbering {
    /// 1부터 센다.
    pub id: usize,
    pub levels: Vec<NativeNumberingLevel>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeBullet {
    pub id: usize,
    /// 화면에 그리는 글자. 그림 글머리표면 그림을 그릴 수 없을 때 쓴다.
    pub text: String,
    pub image: bool,
    #[serde(flatten)]
    pub shape: NativeBulletShape,
}

impl NativeDocumentSession {
    pub fn styles(&self, revision: u64) -> Result<Vec<NativeStyle>, NativeHostError> {
        self.check_revision(revision)?;
        let styles = &self.document().document().doc_info.styles;
        Ok(styles
            .iter()
            .enumerate()
            .map(|(id, style)| NativeStyle {
                id,
                name: style.local_name.clone(),
                english_name: style.english_name.clone(),
                character_style: style.style_type == 1,
                next_style_id: style.next_style_id,
            })
            .collect())
    }

    /// 스타일의 글자 모양과 문단 모양. 글자·문단 모양 창이 읽는 값과 같은 꼴이다.
    pub fn style_shape(&self, revision: u64, id: u8) -> Result<NativeTextShape, NativeHostError> {
        self.check_revision(revision)?;
        style_shape(self.document(), id)
    }

    pub fn numberings(&self, revision: u64) -> Result<Vec<NativeNumbering>, NativeHostError> {
        self.check_revision(revision)?;
        let numberings = &self.document().document().doc_info.numberings;
        Ok(numberings
            .iter()
            .enumerate()
            .map(|(index, numbering)| NativeNumbering {
                id: index + 1,
                levels: numbering
                    .heads
                    .iter()
                    .zip(&numbering.level_formats)
                    .zip(&numbering.level_start_numbers)
                    .map(|((head, format), start)| numbering_level(head, format, *start))
                    .collect(),
            })
            .collect())
    }

    pub fn bullets(&self, revision: u64) -> Result<Vec<NativeBullet>, NativeHostError> {
        self.check_revision(revision)?;
        let bullets = &self.document().document().doc_info.bullets;
        Ok(bullets
            .iter()
            .enumerate()
            .map(|(index, bullet)| {
                let shown = crate::renderer::layout::map_pua_bullet_char(bullet.bullet_char);
                NativeBullet {
                    id: index + 1,
                    text: shown.to_string(),
                    image: bullet.image_bullet != 0,
                    shape: NativeBulletShape {
                        character: bullet.bullet_char.to_string(),
                        align: (bullet.attr & 3) as u8,
                        use_inst_width: bullet.attr & USE_INST_WIDTH != 0,
                        auto_indent: bullet.attr & AUTO_INDENT != 0,
                        width_adjust: bullet.width_adjust,
                        text_offset: bullet.text_distance,
                        char_shape: head_shape(bullet.char_shape_id),
                    },
                }
            })
            .collect())
    }
}

impl NativeEditor {
    pub(super) fn edit_style(
        &mut self,
        revision: u64,
        action: NativeStyleAction,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        use NativeStyleAction as Action;

        self.check_edit_ready(revision)?;
        let retained = self.selection().clone();
        match action {
            Action::ChangeLevel { down } => {
                let paragraphs = self.list_paragraphs()?;
                self.edit_if_changed(revision, |core| {
                    let mut changed = false;
                    with_batch(core, |core| {
                        for position in &paragraphs {
                            changed |= change_level(core, position, down)?;
                        }
                        Ok(())
                    })?;
                    Ok(changed.then_some(retained))
                })
            }
            Action::CopyFormat { position } => {
                let (shape, list) = self.copied_text_shape(&position)?;
                let cell = self.copied_cell_shape(&position)?;
                self.copied_format = Some(CopiedFormat { shape, list, cell });
                Ok(self.outcome(false, false))
            }
            Action::PasteFormat {
                selection,
                cell_block,
                cells,
            } => {
                let copied = self
                    .copied_format
                    .take()
                    .ok_or_else(|| invalid("copy a format first"))?;
                let result = self.paste_format(revision, selection, cell_block, &cells, &copied);
                self.copied_format = Some(copied);
                result
            }
            Action::Create {
                name,
                english_name,
                character_style,
                next_style_id,
                character,
                paragraph,
            } => {
                check_name(&name, true)?;
                check_name(&english_name, false)?;
                if character_style && !paragraph.is_empty() {
                    return Err(invalid("a character style has no paragraph shape"));
                }
                let core = self.session().document();
                let id = core.document().doc_info.styles.len();
                let id = u8::try_from(id).map_err(|_| {
                    NativeHostError::LimitExceeded("a document can have 256 styles".into())
                })?;
                if let Some(next) = next_style_id {
                    check_style(core, next)?;
                }
                let base = core.native_text_paragraph(&retained.focus)?;
                let at = (retained.focus.scalar_offset as usize).saturating_sub(1);
                let created = json!({
                    "name": name,
                    "englishName": english_name,
                    "type": u8::from(character_style),
                    "nextStyleId": next_style_id.unwrap_or(id),
                    "baseCharShapeId": base.char_shape_id_at(at).unwrap_or(0),
                    "baseParaShapeId": base.para_shape_id,
                })
                .to_string();
                self.edit_explicit_ranges_transaction(revision, |core| {
                    if core.create_style_native(&created) != i32::from(id) {
                        return Err(invalid("the style could not be created"));
                    }
                    change_style_shapes(core, id, &character, &paragraph)?;
                    Ok(retained)
                })
            }
            Action::Update {
                id,
                name,
                english_name,
                next_style_id,
                character,
                paragraph,
            } => {
                let core = self.session().document();
                check_style(core, id)?;
                let style = &core.document().doc_info.styles[usize::from(id)];
                if style.style_type == 1 && !paragraph.is_empty() {
                    return Err(invalid("a character style has no paragraph shape"));
                }
                let mut names = Map::new();
                if let Some(name) = name.filter(|name| *name != style.local_name) {
                    check_name(&name, true)?;
                    names.insert("name".into(), name.into());
                }
                if let Some(name) = english_name.filter(|name| *name != style.english_name) {
                    check_name(&name, false)?;
                    names.insert("englishName".into(), name.into());
                }
                if let Some(next) = next_style_id.filter(|next| *next != style.next_style_id) {
                    check_style(core, next)?;
                    names.insert("nextStyleId".into(), next.into());
                }
                self.edit_if_changed(revision, |core| {
                    let named = !names.is_empty();
                    if named
                        && !core.update_style_native(id.into(), &Value::Object(names).to_string())
                    {
                        return Err(invalid("the style could not be changed"));
                    }
                    let shaped = change_style_shapes(core, id, &character, &paragraph)?;
                    Ok((named || shaped).then_some(retained))
                })
            }
            Action::Delete { id } => {
                check_style(self.session().document(), id)?;
                if id == 0 {
                    return Err(NativeHostError::Unsupported(
                        "the default style cannot be deleted".into(),
                    ));
                }
                self.edit_explicit_ranges_transaction(revision, |core| {
                    if !core.delete_style_native(id.into()) {
                        return Err(invalid("the style could not be deleted"));
                    }
                    Ok(retained)
                })
            }
            Action::DefineNumbering { id, levels, target } => {
                let core = self.session().document();
                check_definition(
                    id.unwrap_or(1),
                    core.document().doc_info.numberings.len().max(1),
                )?;
                let paragraphs = self.list_paragraphs()?;
                let definition = json!({ "levels": levels }).to_string();
                self.edit_explicit_ranges_transaction(revision, |core| {
                    let id = core.set_numbering_native(id.unwrap_or(0), &definition)?;
                    match target {
                        NativeNumberingTarget::Selection => {
                            apply_list(core, &paragraphs, "Number", id, None)?;
                        }
                        NativeNumberingTarget::Outline => {
                            let properties = json!({ "outlineNumberingId": id }).to_string();
                            core.set_section_def_native(
                                retained.focus.section as usize,
                                &properties,
                            )?;
                        }
                    }
                    Ok(retained)
                })
            }
            Action::DefineBullet { bullet } => {
                let paragraphs = self.list_paragraphs()?;
                let definition =
                    serde_json::to_string(&bullet).map_err(|_| invalid("invalid bullet"))?;
                self.edit_explicit_ranges_transaction(revision, |core| {
                    let id = core.create_bullet_native(&definition, None)?;
                    apply_list(core, &paragraphs, "Bullet", id, None)?;
                    Ok(retained)
                })
            }
            Action::ApplyList { bullet, id, level } => {
                let info = &self.session().document().document().doc_info;
                let count = if bullet {
                    info.bullets.len()
                } else {
                    info.numberings.len()
                };
                check_definition(id, count)?;
                if level.is_some_and(|level| level > 7) {
                    return Err(invalid("list levels are 0 to 7"));
                }
                let paragraphs = self.list_paragraphs()?;
                let head = if bullet { "Bullet" } else { "Number" };
                self.edit_if_changed(revision, |core| {
                    let changed = apply_list(core, &paragraphs, head, id, level)?;
                    Ok(changed.then_some(retained))
                })
            }
            Action::RestartNumbering { restart } => {
                let caret = &retained.focus;
                if !caret.cell_path.is_empty() {
                    return Err(NativeHostError::Unsupported(
                        "numbering can only be restarted in body paragraphs".into(),
                    ));
                }
                let (section, paragraph) = (caret.section as usize, caret.paragraph as usize);
                let core = self.session().document();
                core.native_editable_text_paragraph(caret)?;
                let before = core.native_text_paragraph(caret)?.clone();
                let numberings = core.document().doc_info.numberings.len();
                let (mode, start) = match restart {
                    NativeNumberingRestart::Continue {} => (0, 1),
                    NativeNumberingRestart::Previous {} => (1, 1),
                    NativeNumberingRestart::New { start } => (2, start),
                };
                // 이미 그 번호로 새로 시작하는 문단은 같은 정의를 또 만들지 않는다.
                let current = core.numbering_restart_properties(section, paragraph);
                if mode == 2 && current == Some((2, start.max(1))) {
                    return self.edit_if_changed(revision, |_| Ok(None));
                }
                self.edit_if_changed(revision, |core| {
                    core.set_numbering_restart_native(section, paragraph, mode, start)?;
                    let after = &core.document().sections[section].paragraphs[paragraph];
                    let changed = after.para_shape_id != before.para_shape_id
                        || after.numbering_restart != before.numbering_restart
                        || core.document().doc_info.numberings.len() != numberings;
                    Ok(changed.then_some(retained))
                })
            }
        }
    }

    fn paste_format(
        &mut self,
        revision: u64,
        selection: NativeTextSelection,
        cell_block: bool,
        cells: &[u32],
        copied: &CopiedFormat,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        if let Some(cell) = copied.cell.as_ref().filter(|_| cell_block) {
            return self.format_table_cells(
                revision,
                selection,
                false,
                NativeCellBorderScope::Each,
                cell.clone(),
                cells,
            );
        }
        let mut shape = copied.shape.clone();
        // 커서만 있으면 문단 모양을 입힌다. 글자 모양은 빈 문단에서만 다음 글자의 모양이 된다.
        if !cell_block && selection.anchor == selection.focus {
            let core = self.session().document();
            if !core
                .native_text_paragraph(&selection.focus)?
                .text
                .is_empty()
            {
                shape.character.clear();
            }
        }
        // 되돌리기로 번호 모양 자체가 사라졌으면 번호는 옮기지 않는다.
        let info = &self.session().document().document().doc_info;
        let definitions = match shape.paragraph.get("headType").and_then(Value::as_str) {
            Some("Number") => info.numberings.len(),
            Some("Bullet") => info.bullets.len(),
            _ => usize::MAX,
        };
        let list = copied.list.map_or(0, usize::from);
        if definitions != usize::MAX && !(1..=definitions).contains(&list) {
            shape.paragraph.remove("headType");
            shape.paragraph.remove("paraLevel");
        }
        self.format_text_shape_with_list(revision, selection, cell_block, shape, copied.list, cells)
    }

    /// 고른 범위의 문단. 보호된 셀에서는 거절한다.
    fn list_paragraphs(&self) -> Result<Vec<NativeTextPosition>, NativeHostError> {
        let core = self.session().document();
        let selection = self.selection();
        core.native_editable_text_paragraph(&selection.focus)?;
        Ok(scalar_spans(core, selection)?
            .into_iter()
            .map(|span| span.position)
            .collect())
    }
}

fn style_shape(core: &DocumentCore, id: u8) -> Result<NativeTextShape, NativeHostError> {
    check_style(core, id)?;
    let style = &core.document().doc_info.styles[usize::from(id)];
    let (character, mut paragraph) = (
        read_shape(core, 0, style.char_shape_id.into(), true)?,
        read_shape(core, 0, style.para_shape_id.into(), false)?,
    );
    if style.style_type == 1 {
        paragraph.clear();
    }
    Ok(NativeTextShape {
        paragraph,
        character,
    })
}

/// 바뀐 값이 있으면 스타일과 그 스타일을 쓰는 글을 함께 바꾼다.
fn change_style_shapes(
    core: &mut DocumentCore,
    id: u8,
    character: &Map<String, Value>,
    paragraph: &Map<String, Value>,
) -> Result<bool, NativeHostError> {
    let current = style_shape(core, id)?;
    let character = prepare_shape(&current.character, character.clone(), true)?;
    let paragraph = prepare_shape(&current.paragraph, paragraph.clone(), false)?;
    if character.is_none() && paragraph.is_none() {
        return Ok(false);
    }
    let empty = || "{}".to_string();
    let character = match character {
        Some(character) => with_font_ids(core, character)?,
        None => empty(),
    };
    if !core.update_style_shapes_native(id.into(), &character, &paragraph.unwrap_or_else(empty)) {
        return Err(invalid("the style shape could not be changed"));
    }
    Ok(true)
}

fn apply_list(
    core: &mut DocumentCore,
    paragraphs: &[NativeTextPosition],
    head: &str,
    id: u16,
    level: Option<u8>,
) -> Result<bool, NativeHostError> {
    let mut changed = false;
    for position in paragraphs {
        let (section, index) = (position.section as usize, position.paragraph as usize);
        let shape = core.native_text_paragraph(position)?.para_shape_id;
        let current = read_shape(core, section, shape.into(), false)?;
        let mut patch = Map::from_iter([
            ("headType".to_string(), json!(head)),
            ("numberingId".to_string(), json!(id)),
        ]);
        if let Some(level) = level {
            patch.insert("paraLevel".into(), level.into());
        }
        patch.retain(|key, value| current.get(key) != Some(value));
        if patch.is_empty() {
            continue;
        }
        changed = true;
        let patch = Value::Object(patch).to_string();
        if position.cell_path.is_empty() {
            core.apply_para_format_native(section, index, &patch)?;
        } else {
            core.apply_para_format_in_cell_by_path(
                section,
                index,
                &legacy_cell_path(&position.cell_path),
                &patch,
            )?;
        }
    }
    Ok(changed)
}

/// 개요 스타일 문단은 옆 수준의 개요 스타일로 바꾸고, 다른 번호·글머리표 문단은 수준만 바꾼다.
fn change_level(
    core: &mut DocumentCore,
    position: &NativeTextPosition,
    down: bool,
) -> Result<bool, NativeHostError> {
    let step = |level: usize| {
        let next = if down {
            level + 1
        } else {
            level.wrapping_sub(1)
        };
        // 줄이는 쪽은 8수준 이상이던 문단도 받는다.
        (next < LIST_LEVELS || (!down && next < level)).then_some(next)
    };
    let (section, index) = (position.section as usize, position.paragraph as usize);
    let path = legacy_cell_path(&position.cell_path);
    let paragraph = core.native_text_paragraph(position)?;
    let styles = &core.document().doc_info.styles;
    let outline = |name: &str| {
        let level = name.strip_prefix("개요")?.trim().parse::<usize>().ok()?;
        level.checked_sub(1)
    };
    if let Some(level) = styles
        .get(usize::from(paragraph.style_id))
        .and_then(|style| outline(&style.local_name))
    {
        let Some(style) = step(level).and_then(|next| {
            styles
                .iter()
                .position(|style| style.style_type == 0 && outline(&style.local_name) == Some(next))
        }) else {
            return Ok(false);
        };
        if path.is_empty() {
            core.apply_style_native(section, index, style)?;
        } else {
            core.apply_cell_style_by_path_native(section, index, &path, style)?;
        }
        return Ok(true);
    }
    let shape = read_shape(core, section, paragraph.para_shape_id.into(), false)?;
    let head = shape.get("headType").and_then(Value::as_str);
    if !matches!(head, Some("Outline" | "Number" | "Bullet")) {
        return Ok(false);
    }
    let level = shape.get("paraLevel").and_then(Value::as_u64).unwrap_or(0) as usize;
    let Some(next) = step(level) else {
        return Ok(false);
    };
    let patch = json!({ "paraLevel": next }).to_string();
    if path.is_empty() {
        core.apply_para_format_native(section, index, &patch)?;
    } else {
        core.apply_para_format_in_cell_by_path(section, index, &path, &patch)?;
    }
    Ok(true)
}

fn numbering_level(head: &NumberingHead, format: &str, start: u32) -> NativeNumberingLevel {
    NativeNumberingLevel {
        format: format.to_string(),
        number_format: head.number_format,
        start: start.max(1),
        align: (head.attr & 3).min(2) as u8,
        use_inst_width: head.attr & USE_INST_WIDTH != 0,
        auto_indent: head.attr & AUTO_INDENT != 0,
        width_adjust: head.width_adjust,
        text_offset: head.text_distance.clamp(0, 100),
        char_shape: head_shape(head.char_shape_id),
    }
}

/// 번호 글자 모양은 그 번호만 준다. 그대로 돌려보내면 같은 모양이 된다.
fn head_shape(id: u32) -> Option<Map<String, Value>> {
    (id != u32::MAX).then(|| Map::from_iter([("baseCharShapeId".to_string(), json!(id))]))
}

fn check_style(core: &DocumentCore, id: u8) -> Result<(), NativeHostError> {
    if usize::from(id) < core.document().doc_info.styles.len() {
        return Ok(());
    }
    Err(invalid("the document has no such style"))
}

fn check_definition(id: u16, count: usize) -> Result<(), NativeHostError> {
    if (1..=count).contains(&usize::from(id)) {
        return Ok(());
    }
    Err(invalid("the document has no such list definition"))
}

/// 파일은 이름 길이를 16비트로 적으므로 넉넉히 줄여 막는다.
fn check_name(name: &str, required: bool) -> Result<(), NativeHostError> {
    if required && name.trim().is_empty() {
        return Err(invalid("a style needs a name"));
    }
    if name.encode_utf16().count() > MAX_STYLE_NAME_UNITS || name.chars().any(char::is_control) {
        return Err(invalid(
            "a style name must be one line of at most 250 characters",
        ));
    }
    Ok(())
}

fn invalid(message: &str) -> NativeHostError {
    NativeHostError::InvalidArgument(message.into())
}
