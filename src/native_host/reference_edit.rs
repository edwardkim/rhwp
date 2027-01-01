//! 링크·책갈피·누름틀을 넣고 고치고 지우는 명령과, 화면이 그 자리를 찾는 물음.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::document_core::hyperlink::HyperlinkTarget;
use crate::document_core::native_interaction::{
    legacy_cell_path, NativeCellPathEntry, NativeStoryKind, NativeTextPosition, NativeTextSelection,
};
use crate::document_core::queries::field_query::ClickHereProperties;
use crate::document_core::queries::{BookmarkHeaderFooter, BookmarkPlace};
use crate::document_core::DocumentCore;
use crate::model::control::{Control, FieldType};
use crate::model::hyperlink::{classify_destination, LinkDestinationKind};

use super::editor::{NativeEditOutcome, NativeEditor};
use super::story_edit::{at_container_ranks, container_ranks, header_footer_start};
use super::{NativeDocumentSession, NativeHostError};

const MAX_LINK_BYTES: usize = 2048;
const MAX_NAME_BYTES: usize = 256;
const MAX_GUIDE_BYTES: usize = 2048;
const MAX_VALUE_BYTES: usize = 8192;

/// 링크가 가리키는 곳. `{"url":"https://…"}`이나 `{"bookmark":"이름"}`이다.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeLinkDestination {
    Url(String),
    Bookmark(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeFieldProperties {
    pub name: String,
    #[serde(default)]
    pub guide: String,
    #[serde(default)]
    pub memo: String,
    /// 읽기 전용 문서에서도 채울 수 있다.
    #[serde(default)]
    pub editable: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NativeReferenceAction {
    /// 고른 글에 링크를 붙인다. 고른 글이 없으면 `text`를 넣고 붙인다.
    InsertLink {
        destination: NativeLinkDestination,
        #[serde(default)]
        text: Option<String>,
    },
    /// 링크의 주소와, `text`가 있으면 보이는 글을 바꾼다.
    UpdateLink {
        position: NativeTextPosition,
        field_id: u32,
        destination: NativeLinkDestination,
        #[serde(default)]
        text: Option<String>,
    },
    /// 링크만 풀고 글은 남긴다.
    RemoveLink {
        position: NativeTextPosition,
        field_id: u32,
    },
    /// 커서 자리나 고른 범위에 책갈피를 넣는다.
    InsertBookmark { name: String },
    /// `place`와 `control`은 책갈피 목록이 준 값이다.
    RenameBookmark {
        place: BookmarkPlace,
        control: usize,
        name: String,
    },
    DeleteBookmark {
        place: BookmarkPlace,
        control: usize,
    },
    /// 커서 자리에 누름틀을 넣는다. 표 칸과 글상자 안에도 넣는다.
    InsertField { field: NativeFieldProperties },
    UpdateField {
        field_id: u32,
        field: NativeFieldProperties,
    },
    /// 그 자리의 누름틀을 채운 글과 함께 지운다.
    RemoveField { position: NativeTextPosition },
    /// 여러 누름틀의 값을 한 번에 바꾼다.
    FillFields { values: Vec<NativeFieldValue> },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeFieldValue {
    pub field_id: u32,
    pub value: String,
}

/// 문서에 있는 누름틀 하나와 채운 값.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeFilledField {
    pub field_id: u32,
    pub name: String,
    pub guide: String,
    pub value: String,
}

/// 한 자리에 걸린 링크.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeLink {
    pub field_id: u32,
    pub selection: NativeTextSelection,
    pub text: String,
    /// 책갈피 링크면 비어 있다.
    pub url: Option<String>,
    pub bookmark: Option<String>,
    /// 주소의 종류. 알 수 없거나 열면 안 되는 주소는 None이다.
    pub destination: Option<LinkDestinationKind>,
}

/// 문서의 책갈피 하나.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeBookmark {
    pub name: String,
    pub block: bool,
    pub place: BookmarkPlace,
    pub control: usize,
    /// 커서를 둘 수 있는 자리면 그 범위. 바탕쪽이나 캡션 안이면 None이다.
    pub selection: Option<NativeTextSelection>,
}

/// 한 자리에 있는 누름틀.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeField {
    pub field_id: u32,
    pub selection: NativeTextSelection,
    /// 채우지 않아 안내문이 보인다.
    pub empty: bool,
    pub properties: NativeFieldProperties,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListedBookmark {
    name: String,
    kind: String,
    place: BookmarkPlace,
    ctrl_idx: usize,
    start: usize,
    #[serde(default)]
    end_para: Option<usize>,
    #[serde(default)]
    end: Option<usize>,
}

impl NativeDocumentSession {
    pub fn link_at(
        &self,
        revision: u64,
        position: &NativeTextPosition,
    ) -> Result<Option<NativeLink>, NativeHostError> {
        self.check_revision(revision)?;
        let core = self.document();
        core.validate_native_text_position(position)?;
        // 링크는 본문·표 칸·글상자에만 둔다. 다른 글에는 링크가 없는 것으로 본다.
        let Ok(links) = core.hyperlinks_native(&link_target(position)) else {
            return Ok(None);
        };
        let offset = position.scalar_offset as usize;
        Ok(links
            .into_iter()
            .filter(|link| (link.start..=link.end).contains(&offset))
            .min_by_key(|link| link.end == offset)
            .map(|link| {
                let web = link.bookmark.is_none();
                NativeLink {
                    field_id: link.field_id,
                    selection: span(position, link.start, link.end),
                    text: link.text,
                    destination: web.then(|| classify_destination(&link.uri)).flatten(),
                    url: web.then_some(link.uri),
                    bookmark: link.bookmark,
                }
            }))
    }

    pub fn bookmarks(&self, revision: u64) -> Result<Vec<NativeBookmark>, NativeHostError> {
        self.check_revision(revision)?;
        let core = self.document();
        let listed: Vec<ListedBookmark> = serde_json::from_str(&core.get_bookmarks_native()?)
            .map_err(|_| invalid("invalid bookmark list"))?;
        Ok(listed
            .into_iter()
            .map(|bookmark| NativeBookmark {
                selection: bookmark_selection(core, &bookmark),
                name: bookmark.name,
                block: bookmark.kind == "block",
                place: bookmark.place,
                control: bookmark.ctrl_idx,
            })
            .collect())
    }

    pub fn field_at(
        &self,
        revision: u64,
        position: &NativeTextPosition,
    ) -> Result<Option<NativeField>, NativeHostError> {
        self.check_revision(revision)?;
        field_at(self.document(), position)
    }

    pub fn fields(&self, revision: u64) -> Result<Vec<NativeFilledField>, NativeHostError> {
        self.check_revision(revision)?;
        // 번호가 겹친 누름틀은 앞의 것만 채울 수 있으므로 하나만 보인다.
        let mut seen = std::collections::HashSet::new();
        Ok(self
            .document()
            .collect_all_fields()
            .into_iter()
            .filter(|entry| entry.field.field_type == FieldType::ClickHere)
            .filter(|entry| seen.insert(entry.field.field_id))
            .map(|entry| {
                let properties = ClickHereProperties::of(&entry.field);
                NativeFilledField {
                    field_id: entry.field.field_id,
                    name: properties.name,
                    guide: properties.guide,
                    value: entry.value,
                }
            })
            .collect())
    }
}

impl NativeEditor {
    pub(super) fn edit_reference(
        &mut self,
        revision: u64,
        action: NativeReferenceAction,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        use NativeReferenceAction as Action;
        match action {
            Action::InsertLink { destination, text } => {
                self.insert_link(revision, &destination, text.as_deref())
            }
            Action::UpdateLink {
                position,
                field_id,
                destination,
                text,
            } => self.update_link(revision, &position, field_id, &destination, text.as_deref()),
            Action::RemoveLink { position, field_id } => {
                let link = self.link_with_id(revision, &position, field_id)?;
                self.edit_explicit_ranges_transaction(revision, |core| {
                    core.remove_hyperlink_with_format_native(
                        &link_target(&position),
                        field_id,
                        true,
                    )?;
                    Ok(collapsed(link.selection.focus))
                })
            }
            Action::InsertBookmark { name } => self.insert_bookmark(revision, &name),
            Action::RenameBookmark {
                place,
                control,
                name,
            } => {
                check_line(&name, MAX_NAME_BYTES, false)?;
                self.edit_keeping_caret(revision, |core| {
                    accepted(core.rename_bookmark_at_native(&place, control, &name)?)
                })
            }
            Action::DeleteBookmark { place, control } => self
                .edit_keeping_caret(revision, |core| {
                    accepted(core.delete_bookmark_at_native(&place, control)?)
                }),
            Action::InsertField { field } => self.insert_field(revision, &field),
            Action::UpdateField { field_id, field } => {
                check_field(&field)?;
                self.edit_keeping_caret(revision, |core| {
                    let updated =
                        core.update_click_here_properties(field_id, &core_properties(&field));
                    if !updated {
                        return Err(invalid("this field does not exist"));
                    }
                    Ok(())
                })
            }
            Action::FillFields { values } => {
                let known = self.session().fields(revision)?;
                for filled in &values {
                    // 안내문 자리에 들어가는 글이므로 문단을 나누지 않는다.
                    check_line(&filled.value, MAX_VALUE_BYTES, true)?;
                    if !known.iter().any(|field| field.field_id == filled.field_id) {
                        return Err(invalid("this field does not exist"));
                    }
                }
                self.edit_keeping_caret(revision, |core| {
                    for NativeFieldValue { field_id, value } in &values {
                        accepted(core.set_field_value_by_id(*field_id, value)?)?;
                    }
                    Ok(())
                })
            }
            Action::RemoveField { position } => {
                let field = field_at(self.session().document(), &position)?
                    .ok_or_else(|| invalid("there is no field at this position"))?;
                self.edit_explicit_ranges_transaction(revision, |core| {
                    let offset = position.scalar_offset as usize;
                    let (section, paragraph) = host(&position);
                    accepted(if position.cell_path.is_empty() {
                        core.remove_field_at(section, paragraph, offset)?
                    } else {
                        let path = legacy_cell_path(&position.cell_path);
                        core.remove_field_at_by_path(section, paragraph, &path, offset)?
                    })?;
                    Ok(collapsed(field.selection.anchor))
                })
            }
        }
    }

    fn insert_link(
        &mut self,
        revision: u64,
        destination: &NativeLinkDestination,
        text: Option<&str>,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let selection = self.selection().clone();
        let (start, end) = selection.ordered();
        let (start, mut end) = (start.clone(), end.clone());
        let core = self.session().document();
        Self::check_editable_text_span(core, &selection)?;
        if !same_paragraph(&start, &end) {
            return Err(invalid("a link must stay in one paragraph"));
        }
        let text = match (start == end, text) {
            (true, Some(text)) => {
                check_line(text, MAX_LINK_BYTES, false)?;
                end.scalar_offset += text.chars().count() as u32;
                text
            }
            (true, None) => return Err(invalid("a link needs text")),
            (false, Some(_)) => return Err(invalid("the selected text becomes the link text")),
            (false, None) => "",
        };
        self.edit_explicit_ranges_transaction(revision, |core| {
            if !text.is_empty() {
                Self::apply_replacement(core, &collapsed(start.clone()), text)?;
            }
            attach_link(core, &start, &end, destination)?;
            Ok(collapsed(end))
        })
    }

    fn update_link(
        &mut self,
        revision: u64,
        position: &NativeTextPosition,
        field_id: u32,
        destination: &NativeLinkDestination,
        text: Option<&str>,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let link = self.link_with_id(revision, position, field_id)?;
        if let Some(text) = text {
            check_line(text, MAX_LINK_BYTES, false)?;
        }
        let (start, mut end) = (link.selection.anchor, link.selection.focus);
        if let Some(text) = text {
            end.scalar_offset = start.scalar_offset + text.chars().count() as u32;
        }
        let same_kind =
            link.bookmark.is_some() == matches!(destination, NativeLinkDestination::Bookmark(_));
        self.edit_explicit_ranges_transaction(revision, |core| {
            let target = link_target(position);
            if let Some(text) = text.filter(|text| *text != link.text) {
                core.replace_hyperlink_text_native(&target, field_id, text)?;
            }
            match destination {
                NativeLinkDestination::Url(url) if same_kind => {
                    core.update_hyperlink_native(&target, field_id, url)?;
                }
                NativeLinkDestination::Bookmark(name) if same_kind => {
                    core.update_bookmark_hyperlink_native(&target, field_id, name)?;
                }
                _ => {
                    // 종류가 바뀌면 필드 정보도 함께 달라지므로 새로 붙인다.
                    core.remove_hyperlink_with_format_native(&target, field_id, false)?;
                    attach_link(core, &start, &end, destination)?;
                }
            }
            Ok(collapsed(end))
        })
    }

    fn link_with_id(
        &self,
        revision: u64,
        position: &NativeTextPosition,
        field_id: u32,
    ) -> Result<NativeLink, NativeHostError> {
        self.session()
            .link_at(revision, position)?
            .filter(|link| link.field_id == field_id)
            .ok_or_else(|| invalid("there is no such link at this position"))
    }

    fn insert_bookmark(
        &mut self,
        revision: u64,
        name: &str,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        check_line(name, MAX_NAME_BYTES, false)?;
        let selection = self.selection().clone();
        let core = self.session().document();
        Self::check_editable_text_span(core, &selection)?;
        let (start, end) = selection.ordered();
        let place = bookmark_place(core, start)?;
        let offset = start.scalar_offset as usize;
        let block = (start != end).then(|| (end.leaf_paragraph() as usize, end.scalar_offset));
        self.edit_keeping_caret(revision, |core| {
            accepted(match block {
                Some((paragraph, end)) => {
                    core.add_block_bookmark_native(&place, offset, paragraph, end as usize, name)?
                }
                None => core.add_bookmark_at_native(&place, offset, name)?,
            })
        })
    }

    fn insert_field(
        &mut self,
        revision: u64,
        field: &NativeFieldProperties,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        check_field(field)?;
        let caret = self.selection().focus.clone();
        let core = self.session().document();
        if self.selection().anchor != caret {
            return Err(invalid("a field needs a caret, not a selection"));
        }
        Self::check_editable_text_span(core, self.selection())?;
        if core.native_story(&caret).is_some() {
            return Err(NativeHostError::Unsupported(
                "fields go in the body, table cells and text boxes".into(),
            ));
        }
        self.edit_explicit_ranges_transaction(revision, |core| {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Inserted {
                char_offset: u32,
            }

            let (section, paragraph) = host(&caret);
            let offset = caret.scalar_offset as usize;
            let NativeFieldProperties {
                name,
                guide,
                memo,
                editable,
            } = field;
            let inserted = if caret.cell_path.is_empty() {
                core.insert_click_here_field_at(
                    section, paragraph, offset, guide, memo, name, *editable,
                )?
            } else {
                let path = legacy_cell_path(&caret.cell_path);
                core.insert_click_here_field_at_by_path(
                    section, paragraph, &path, offset, guide, memo, name, *editable,
                )?
            };
            let inserted: Inserted = serde_json::from_str(&inserted)
                .map_err(|_| invalid("invalid field insertion result"))?;
            let mut inside = caret;
            inside.scalar_offset = inserted.char_offset;
            inside.inline_affinity = 0;
            Ok(collapsed(inside))
        })
    }

    /// 글자를 바꾸지 않는 편집. 표식을 넣고 빼면 컨트롤 번호가 밀리므로 커서 주소를 맞춘다.
    pub(super) fn edit_keeping_caret(
        &mut self,
        revision: u64,
        edit: impl FnOnce(&mut DocumentCore) -> Result<(), NativeHostError>,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let selection = self.selection().clone();
        let core = self.session().document();
        let anchor = container_ranks(core, &selection.anchor);
        let focus = container_ranks(core, &selection.focus);
        self.edit_explicit_ranges_transaction(revision, |core| {
            edit(core)?;
            Ok(NativeTextSelection {
                anchor: at_container_ranks(core, selection.anchor, &anchor)?,
                focus: at_container_ranks(core, selection.focus, &focus)?,
            })
        })
    }
}

fn attach_link(
    core: &mut DocumentCore,
    start: &NativeTextPosition,
    end: &NativeTextPosition,
    destination: &NativeLinkDestination,
) -> Result<(), NativeHostError> {
    let target = link_target(start);
    let (start, end) = (start.scalar_offset as usize, end.scalar_offset as usize);
    match destination {
        NativeLinkDestination::Url(url) => {
            check_line(url, MAX_LINK_BYTES, false)?;
            core.insert_hyperlink_native(&target, start, end, url)?
        }
        NativeLinkDestination::Bookmark(name) => {
            core.insert_bookmark_hyperlink_native(&target, start, end, name)?
        }
    };
    Ok(())
}

fn link_target(position: &NativeTextPosition) -> HyperlinkTarget {
    let (section, para) = host(position);
    HyperlinkTarget {
        section,
        para,
        cell_path: legacy_cell_path(&position.cell_path),
    }
}

fn field_at(
    core: &DocumentCore,
    position: &NativeTextPosition,
) -> Result<Option<NativeField>, NativeHostError> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Found {
        in_field: bool,
        #[serde(default)]
        field_id: u32,
        #[serde(default)]
        start_char_idx: usize,
        #[serde(default)]
        end_char_idx: usize,
        #[serde(default)]
        control_index: usize,
    }

    let paragraph = core.native_text_paragraph(position)?;
    let (section, host_paragraph) = host(position);
    let offset = position.scalar_offset as usize;
    let found = if position.cell_path.is_empty() {
        core.get_field_info_at(section, host_paragraph, offset)
    } else {
        let path = legacy_cell_path(&position.cell_path);
        core.get_field_info_at_by_path(section, host_paragraph, &path, offset)
    };
    let found: Found =
        serde_json::from_str(&found).map_err(|_| invalid("invalid field information"))?;
    if !found.in_field {
        return Ok(None);
    }
    let Some(Control::Field(field)) = paragraph.controls.get(found.control_index) else {
        return Ok(None);
    };
    let properties = ClickHereProperties::of(field);
    Ok(Some(NativeField {
        field_id: found.field_id,
        selection: span(position, found.start_char_idx, found.end_char_idx),
        empty: found.start_char_idx == found.end_char_idx,
        properties: NativeFieldProperties {
            name: properties.name,
            guide: properties.guide,
            memo: properties.memo,
            editable: properties.editable,
        },
    }))
}

fn core_properties(field: &NativeFieldProperties) -> ClickHereProperties {
    ClickHereProperties {
        name: field.name.clone(),
        guide: field.guide.clone(),
        memo: field.memo.clone(),
        editable: field.editable,
    }
}

/// 커서 주소를 책갈피 주소로 바꾼다. 머리말·꼬리말 안은 그 종류와 적용 쪽으로 가리킨다.
fn bookmark_place(
    core: &DocumentCore,
    position: &NativeTextPosition,
) -> Result<BookmarkPlace, NativeHostError> {
    let (section, para) = host(position);
    let mut cell_path = legacy_cell_path(&position.cell_path);
    let story = core.native_story(position).filter(|story| {
        matches!(
            story.kind,
            NativeStoryKind::Header | NativeStoryKind::Footer
        )
    });
    let Some(story) = story else {
        return Ok(BookmarkPlace {
            section,
            para,
            cell_path,
            header_footer: None,
        });
    };
    let is_header = story.kind == NativeStoryKind::Header;
    let apply_to = story.apply_to.unwrap_or(0);
    let mut first = header_footer_start(core, section, is_header, apply_to)?;
    first.cell_path[0].paragraph = position.cell_path[0].paragraph;
    if first.paragraph != position.paragraph || first.cell_path[0] != position.cell_path[0] {
        return Err(NativeHostError::Unsupported(
            "this header or footer is covered by another one".into(),
        ));
    }
    let para = cell_path.remove(0).2;
    Ok(BookmarkPlace {
        section,
        para,
        cell_path,
        header_footer: Some(BookmarkHeaderFooter {
            is_header,
            apply_to,
        }),
    })
}

/// 책갈피 자리에 커서를 둘 수 있으면 그 범위를 준다.
fn bookmark_selection(
    core: &DocumentCore,
    bookmark: &ListedBookmark,
) -> Option<NativeTextSelection> {
    let place = &bookmark.place;
    let mut position = match place.header_footer {
        Some(BookmarkHeaderFooter {
            is_header,
            apply_to,
        }) if apply_to <= 2 => {
            let mut start = header_footer_start(core, place.section, is_header, apply_to).ok()?;
            start.set_leaf_paragraph(place.para.try_into().ok()?);
            start
        }
        Some(_) => return None,
        None => NativeTextPosition {
            section: place.section.try_into().ok()?,
            paragraph: place.para.try_into().ok()?,
            scalar_offset: 0,
            cell_path: Vec::new(),
            inline_affinity: 0,
        },
    };
    for &(control, cell, paragraph) in &place.cell_path {
        position.cell_path.push(NativeCellPathEntry {
            control: control.try_into().ok()?,
            cell: cell.try_into().ok()?,
            paragraph: paragraph.try_into().ok()?,
        });
    }
    position.scalar_offset = bookmark.start.try_into().ok()?;
    let mut focus = position.clone();
    if let (Some(paragraph), Some(end)) = (bookmark.end_para, bookmark.end) {
        focus.set_leaf_paragraph(paragraph.try_into().ok()?);
        focus.scalar_offset = end.try_into().ok()?;
    }
    let selection = NativeTextSelection {
        anchor: position,
        focus,
    };
    NativeEditor::validate_selection(core, &selection).ok()?;
    Some(selection)
}

fn accepted(result: String) -> Result<(), NativeHostError> {
    let result: Value =
        serde_json::from_str(&result).map_err(|_| invalid("invalid document edit result"))?;
    if result["ok"] == true {
        return Ok(());
    }
    Err(NativeHostError::InvalidArgument(
        result["error"]
            .as_str()
            .unwrap_or("the document edit was rejected")
            .to_string(),
    ))
}

fn check_field(field: &NativeFieldProperties) -> Result<(), NativeHostError> {
    check_line(&field.name, MAX_NAME_BYTES, true)?;
    check_line(&field.guide, MAX_GUIDE_BYTES, true)?;
    check_line(&field.memo, MAX_GUIDE_BYTES, true)
}

fn check_line(value: &str, max: usize, allow_empty: bool) -> Result<(), NativeHostError> {
    if value.len() > max
        || (!allow_empty && value.trim().is_empty())
        || value.chars().any(char::is_control)
    {
        return Err(invalid("this value must be one line within its size limit"));
    }
    Ok(())
}

fn host(position: &NativeTextPosition) -> (usize, usize) {
    (position.section as usize, position.paragraph as usize)
}

fn same_paragraph(a: &NativeTextPosition, b: &NativeTextPosition) -> bool {
    a.section == b.section && a.paragraph == b.paragraph && a.cell_path == b.cell_path
}

fn span(position: &NativeTextPosition, start: usize, end: usize) -> NativeTextSelection {
    let at = |offset: usize| NativeTextPosition {
        scalar_offset: offset as u32,
        inline_affinity: 0,
        ..position.clone()
    };
    NativeTextSelection {
        anchor: at(start),
        focus: at(end),
    }
}

fn collapsed(position: NativeTextPosition) -> NativeTextSelection {
    NativeTextSelection {
        anchor: position.clone(),
        focus: position,
    }
}

fn invalid(message: &str) -> NativeHostError {
    NativeHostError::InvalidArgument(message.into())
}
