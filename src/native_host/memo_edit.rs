//! 메모를 넣고 고치고 지우고 댓글을 다는 명령과 메모 모양.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::document_core::native_interaction::{
    legacy_cell_path, NativeCellPathEntry, NativeTextPosition,
};
use crate::document_core::queries::memo_query::{MemoError, MemoErrorCode};
use crate::document_core::DocumentCore;

use super::editor::{NativeEditOutcome, NativeEditor};
use super::{NativeDocumentSession, NativeHostError};

const MAX_MEMO_BYTES: usize = 400_000;
const MAX_AUTHOR_BYTES: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NativeMemoAction {
    /// 고른 글에 메모를 단다.
    Insert {
        author: String,
        text: String,
    },
    SetText {
        id: u32,
        text: String,
    },
    /// 메모와 거기 달린 댓글을 지운다. 본문 글은 남는다.
    Remove {
        id: u32,
    },
    Reply {
        id: u32,
        author: String,
        text: String,
    },
    /// 메모 상자의 너비·선·색을 바꾼다. `section`이 없으면 문서 전체다.
    SetShape {
        #[serde(default)]
        section: Option<u32>,
        shape: NativeMemoShape,
    },
}

/// 메모 상자의 모양. 너비는 HWPUNIT, 색은 `#RRGGBB`다.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeMemoShape {
    pub width: u32,
    pub line_type: u8,
    pub line_width: u8,
    pub line_color: String,
    pub fill_color: String,
    pub active_color: String,
}

/// 문서 순서로 센 메모 하나.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeMemo {
    pub id: u32,
    /// 댓글이면 그 메모의 번호.
    pub parent: Option<u32>,
    pub author: String,
    pub text: String,
    pub date: Option<String>,
    pub editable: bool,
    /// 메모를 단 글. 머리말처럼 커서를 둘 수 없는 자리면 None이다.
    pub anchor: Option<NativeTextPosition>,
    pub anchor_end: Option<NativeTextPosition>,
    pub anchor_text: String,
}

impl NativeDocumentSession {
    pub fn memos(&self, revision: u64) -> Result<Vec<NativeMemo>, NativeHostError> {
        self.check_revision(revision)?;
        let core = self.document();
        let entries: Vec<Value> = serde_json::from_str(&core.get_memo_list_json())
            .map_err(|_| invalid("invalid memo list"))?;
        entries.iter().map(|entry| memo(core, entry)).collect()
    }

    pub fn memo_shape(
        &self,
        revision: u64,
        section: u32,
    ) -> Result<NativeMemoShape, NativeHostError> {
        self.check_revision(revision)?;
        let shape = self
            .document()
            .get_memo_shape_json(section as usize)
            .map_err(memo_error)?;
        serde_json::from_str(&shape).map_err(|_| invalid("invalid memo shape"))
    }
}

impl NativeEditor {
    pub(super) fn edit_memo(
        &mut self,
        revision: u64,
        action: NativeMemoAction,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        use NativeMemoAction as Action;

        self.check_edit_ready(revision)?;
        match action {
            Action::Insert { author, text } => {
                let content = memo_content(&author, &text)?;
                let selection = self.selection().clone();
                let core = self.session().document();
                Self::check_editable_text_span(core, &selection)?;
                let (start, end) = selection.ordered();
                if start.cell_path != end.cell_path || start.paragraph != end.paragraph {
                    return Err(NativeHostError::Unsupported(
                        "a memo can only cover text in one paragraph".into(),
                    ));
                }
                if start.scalar_offset == end.scalar_offset {
                    return Err(invalid("select the text to comment on first"));
                }
                self.edit_keeping_caret(revision, |core| {
                    let (section, paragraph) = (start.section as usize, start.paragraph as usize);
                    let range = (start.scalar_offset as usize, end.scalar_offset as usize);
                    if start.cell_path.is_empty() {
                        core.insert_memo_json_native(section, paragraph, range.0, range.1, &content)
                    } else {
                        let path =
                            DocumentCore::format_path_json(&legacy_cell_path(&start.cell_path));
                        core.insert_memo_by_path_json_native(
                            section, paragraph, &path, range.0, range.1, &content,
                        )
                    }
                    .map(drop)
                    .map_err(memo_error)
                })
            }
            Action::SetText { id, text } => {
                check_size(&text, MAX_MEMO_BYTES)?;
                let current = self
                    .session()
                    .memos(revision)?
                    .into_iter()
                    .find(|memo| memo.id == id);
                if current.is_some_and(|memo| memo.text == text) {
                    return Ok(self.outcome(false, false));
                }
                self.edit_keeping_caret(revision, |core| {
                    core.set_memo_text(id, &text).map(drop).map_err(memo_error)
                })
            }
            Action::Remove { id } => self.edit_keeping_caret(revision, |core| {
                core.remove_memo(id).map(drop).map_err(memo_error)
            }),
            Action::Reply { id, author, text } => {
                let content = memo_content(&author, &text)?;
                self.edit_keeping_caret(revision, |core| {
                    core.insert_memo_reply_json_native(id, &content)
                        .map(drop)
                        .map_err(memo_error)
                })
            }
            Action::SetShape { section, mut shape } => {
                for color in [
                    &mut shape.line_color,
                    &mut shape.fill_color,
                    &mut shape.active_color,
                ] {
                    color.make_ascii_uppercase();
                }
                let sections = self.session().document().document().sections.len() as u32;
                let mut targets = match section {
                    Some(section) => section..section.saturating_add(1),
                    None => 0..sections,
                };
                let same = targets.try_fold(true, |same, index| {
                    Ok::<_, NativeHostError>(
                        same && self.session().memo_shape(revision, index)? == shape,
                    )
                })?;
                if same {
                    return Ok(self.outcome(false, false));
                }
                let shape =
                    serde_json::to_string(&shape).map_err(|_| invalid("invalid memo shape"))?;
                self.edit_keeping_caret(revision, |core| {
                    core.set_memo_shape_json(section.map(|index| index as usize), &shape)
                        .map(drop)
                        .map_err(memo_error)
                })
            }
        }
    }
}

fn memo(core: &DocumentCore, entry: &Value) -> Result<NativeMemo, NativeHostError> {
    let text = |key: &str| entry[key].as_str().unwrap_or_default().to_string();
    let index = |value: &Value| value.as_u64().and_then(|value| u32::try_from(value).ok());
    let position = |offset: &Value| {
        let mut position = NativeTextPosition {
            section: index(&entry["sectionIndex"])?,
            paragraph: index(&entry["paraIndex"])?,
            scalar_offset: index(offset)?,
            cell_path: Vec::new(),
            inline_affinity: 0,
        };
        for step in entry["path"].as_array().into_iter().flatten() {
            position.cell_path.push(NativeCellPathEntry {
                control: index(&step["controlIndex"])?,
                cell: index(&step["cellIndex"]).unwrap_or(0),
                paragraph: index(&step["paraIndex"])?,
            });
        }
        core.validate_native_text_position(&position)
            .is_ok()
            .then_some(position)
    };
    let (anchor, anchor_end) = (
        position(&entry["startCharIdx"]),
        position(&entry["endCharIdx"]),
    );
    let anchor_text = match (&anchor, &anchor_end) {
        (Some(start), Some(end)) => core
            .native_text_paragraph(start)?
            .text
            .chars()
            .skip(start.scalar_offset as usize)
            .take(end.scalar_offset.saturating_sub(start.scalar_offset) as usize)
            .collect(),
        _ => String::new(),
    };
    Ok(NativeMemo {
        id: index(&entry["id"]).ok_or_else(|| invalid("invalid memo list"))?,
        parent: index(&entry["parentId"]),
        author: text("author"),
        text: text("text"),
        date: entry["date"].as_str().map(str::to_string),
        editable: entry["editable"] == true,
        anchor,
        anchor_end,
        anchor_text,
    })
}

fn memo_content(author: &str, text: &str) -> Result<String, NativeHostError> {
    check_size(author, MAX_AUTHOR_BYTES)?;
    check_size(text, MAX_MEMO_BYTES)?;
    Ok(json!({ "author": author, "text": text }).to_string())
}

fn check_size(value: &str, limit: usize) -> Result<(), NativeHostError> {
    if value.len() <= limit {
        return Ok(());
    }
    Err(NativeHostError::LimitExceeded(
        "the memo text is too long".into(),
    ))
}

fn memo_error(error: MemoError) -> NativeHostError {
    match error.code {
        MemoErrorCode::TextTooLong | MemoErrorCode::InvalidAuthor => {
            NativeHostError::LimitExceeded(error.message)
        }
        MemoErrorCode::UnsupportedPlace | MemoErrorCode::ReadOnly | MemoErrorCode::Overlap => {
            NativeHostError::Unsupported(error.message)
        }
        _ => NativeHostError::InvalidArgument(error.message),
    }
}

fn invalid(message: &str) -> NativeHostError {
    NativeHostError::InvalidArgument(message.into())
}
