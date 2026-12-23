//! Bounded body and cell text clipboard adapters; the OS clipboard belongs to the host.
//!
//! HTML uses the core's existing formatting importer/exporter, not a browser or
//! a general HTML sanitizer. Plain-text paste uses the editor's inline edges when
//! splitting paragraphs in the body or in a cell.
//! Empty body HTML and empty text preserve selection/history.

mod fragment;
mod html_objects;
pub use fragment::{NativeClipboardSource, MAX_FRAGMENT_BYTES};
pub use html_objects::MAX_HTML_OBJECT_BYTES;
use std::borrow::Cow;

use quick_xml::events::Event;
use quick_xml::Reader;
use serde::{Deserialize, Serialize};

use crate::document_core::native_interaction::{
    legacy_cell_path, NativeTextPosition, NativeTextSelection,
};
use crate::DocumentCore;

use super::editor::{NativeEditOutcome, NativeEditor};
use super::NativeHostError;

pub const MAX_CLIPBOARD_BYTES: usize = 1024 * 1024;
/// Bound the number of core split/reflow operations in one plain-text paste.
pub const MAX_CLIPBOARD_PARAGRAPHS: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeClipboardPayload {
    pub plain_text: String,
    /// None for cell text, an empty selection or a body fragment that the
    /// existing HTML exporter would omit. Plain text remains lossless.
    pub html: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct HtmlPasteResult {
    ok: bool,
    para_idx: Option<u32>,
    char_offset: Option<u32>,
    error: Option<String>,
}

impl NativeEditor {
    /// Read-only, including revision/history/selection. Active preedit is not a
    /// committed clipboard selection and must be resolved by the host first.
    pub fn copy_selection(
        &self,
        expected_revision: u64,
    ) -> Result<NativeClipboardPayload, NativeHostError> {
        self.check_edit_ready(expected_revision)?;
        let selection = self.selection();
        // A logical range can contain an object even when its scalar length is zero.
        // The text clipboard cannot round-trip it. Reject before cut can mutate the document.
        if Self::selection_has_inline_objects(self.session().document(), selection)? {
            return Err(NativeHostError::Unsupported(
                "text clipboard cannot preserve selected inline objects".into(),
            ));
        }
        let cell = !selection.anchor.cell_path.is_empty();
        let (bytes, empty_fragment) =
            clipboard_selection_size(self.session().document(), selection)?;
        if bytes == 0 {
            return Ok(NativeClipboardPayload {
                plain_text: String::new(),
                html: None,
            });
        }
        if !cell {
            Self::check_exportable_text_span(self.session().document(), selection)?;
        }
        let plain_text = self.selected_text(selection);
        check_text_controls(&plain_text)?;
        let (start, end) = selection.ordered();
        let html = if cell || empty_fragment {
            None
        } else {
            let exported = self.session().document().export_selection_html_native(
                start.section as usize,
                start.paragraph as usize,
                start.scalar_offset as usize,
                end.paragraph as usize,
                end.scalar_offset as usize,
            )?;
            Some(compact_exported_html(&exported)?.into_owned())
        };
        if plain_text
            .len()
            .checked_add(html.as_ref().map_or(0, String::len))
            .is_none_or(|size| size > MAX_CLIPBOARD_BYTES)
        {
            return Err(clipboard_limit());
        }
        Ok(NativeClipboardPayload { plain_text, html })
    }

    /// Payload construction completes before deletion, so export/limit failures
    /// cannot cut content. The returned payload is for host clipboard ownership.
    pub fn cut_selection(
        &mut self,
        expected_revision: u64,
    ) -> Result<(NativeClipboardPayload, NativeEditOutcome), NativeHostError> {
        let payload = self.copy_selection(expected_revision)?;
        let outcome = self.replace_selection(expected_revision, "")?;
        Ok((payload, outcome))
    }

    pub fn paste_text(
        &mut self,
        expected_revision: u64,
        text: &str,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.check_edit_ready(expected_revision)?;
        check_input_size(text)?;
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        check_text_controls(&text)?;
        if text.is_empty() {
            return self.set_selection(expected_revision, self.selection().clone());
        }
        let selection = self.selection().clone();
        if !text.contains('\n') {
            return self.replace_range_with_controls(expected_revision, &selection, &text);
        }
        let (start, end) = selection.ordered();
        if !start.cell_path.is_empty() {
            super::commands::check_structural_cell_paragraph(self.session().document(), start)?;
            super::commands::check_structural_cell_paragraph(self.session().document(), end)?;
        }
        let lines: Vec<&str> = text
            .split('\n')
            .take(MAX_CLIPBOARD_PARAGRAPHS + 1)
            .collect();
        if lines.len() > MAX_CLIPBOARD_PARAGRAPHS {
            return Err(NativeHostError::LimitExceeded(
                "clipboard paragraph limit exceeded".into(),
            ));
        }
        // The comparison allocates selected text only after its byte bound is
        // known; replacing a larger selection with a small payload is allowed.
        if clipboard_selection_size(self.session().document(), &selection)
            .ok()
            .is_some_and(|(bytes, _)| bytes == text.len())
            && self.selected_text(&selection) == text
        {
            return self.set_selection(
                expected_revision,
                NativeTextSelection {
                    anchor: end.clone(),
                    focus: end.clone(),
                },
            );
        }
        self.edit_transaction(expected_revision, |core| {
            let mut caret = Self::replacement_end(&selection, lines[0])?;
            Self::apply_replacement(core, &selection, lines[0])?;
            for line in &lines[1..] {
                let mut next = caret.focus;
                let offset = core.native_layout_offset(&next)?;
                let section = next.section as usize;
                let paragraph = next.paragraph as usize;
                if next.cell_path.is_empty() {
                    core.split_paragraph_native(section, paragraph, offset, None)?;
                } else {
                    core.split_paragraph_in_cell_by_path(
                        section,
                        paragraph,
                        &legacy_cell_path(&next.cell_path),
                        offset,
                        None,
                    )?;
                }
                next.set_leaf_paragraph(
                    next.leaf_paragraph()
                        .checked_add(1)
                        .ok_or_else(clipboard_limit)?,
                );
                // The following line is inserted before any objects carried into the new paragraph.
                next.scalar_offset = 0;
                next.inline_affinity = 0;
                caret = NativeTextSelection {
                    anchor: next.clone(),
                    focus: next,
                };
                if !line.is_empty() {
                    Self::apply_replacement(core, &caret, line)?;
                    caret = Self::replacement_end(&caret, line)?;
                }
            }
            Ok(caret)
        })
    }

    pub fn paste_html(
        &mut self,
        expected_revision: u64,
        html: &str,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.check_edit_ready(expected_revision)?;
        self.require_body_selection("clipboard HTML paste")?;
        check_input_size(html)?;
        let html = prepare_body_html(html)?;
        let selection = self.selection().clone();
        if html.trim().is_empty() {
            return self.set_selection(expected_revision, selection);
        }
        let (start, end) = selection.ordered();
        check_imported_paragraphs(self.session().document(), start, end)?;
        let mut empty_html = false;
        let result = self.edit_transaction(expected_revision, |core| {
            if start != end {
                Self::apply_replacement(core, &selection, "")?;
            }
            let before_count = core.document().sections[start.section as usize]
                .paragraphs
                .len();
            let json = core.paste_html_native(
                start.section as usize,
                start.paragraph as usize,
                start.scalar_offset as usize,
                &html,
            )?;
            let imported: HtmlPasteResult = serde_json::from_str(&json).map_err(|_| {
                NativeHostError::InvalidArgument(
                    "HTML importer returned an invalid caret response".into(),
                )
            })?;
            if !imported.ok {
                if imported.error.as_deref() == Some("empty html")
                    && imported.para_idx.is_none()
                    && imported.char_offset.is_none()
                {
                    empty_html = true;
                }
                return Err(NativeHostError::InvalidArgument(
                    "HTML contained no supported content".into(),
                ));
            }
            if imported.error.is_some() {
                return Err(NativeHostError::InvalidArgument(
                    "HTML importer returned conflicting status".into(),
                ));
            }
            let mut focus = start.clone();
            focus.paragraph = imported.para_idx.ok_or_else(invalid_import_caret)?;
            focus.scalar_offset = imported.char_offset.ok_or_else(invalid_import_caret)?;
            let after_count = core.document().sections[start.section as usize]
                .paragraphs
                .len();
            let added = after_count
                .checked_sub(before_count)
                .ok_or_else(invalid_import_caret)?;
            if added >= MAX_CLIPBOARD_PARAGRAPHS {
                return Err(NativeHostError::LimitExceeded(
                    "clipboard paragraph limit exceeded".into(),
                ));
            }
            let last = (start.paragraph as usize)
                .checked_add(added)
                .ok_or_else(invalid_import_caret)?;
            if focus.paragraph as usize != last {
                return Err(invalid_import_caret());
            }
            // Validate every inserted paragraph, not only the final caret: the
            // importer may put a table between two otherwise valid body lines.
            check_imported_paragraphs(core, start, &focus)?;
            Self::validate_selection(
                core,
                &NativeTextSelection {
                    anchor: start.clone(),
                    focus: focus.clone(),
                },
            )?;
            if added == 0 && focus == *start {
                // <p></p> can return success after interning styles. Roll back
                // those changes and any prior selection deletion as a no-op.
                empty_html = true;
                return Err(NativeHostError::InvalidArgument(
                    "HTML inserted no content".into(),
                ));
            }
            Ok(NativeTextSelection {
                anchor: focus.clone(),
                focus,
            })
        });
        match result {
            // A failed snapshot restore is Core, not InvalidArgument, and is
            // propagated rather than misreported as a successful no-op.
            Err(NativeHostError::InvalidArgument(_)) if empty_html => {
                self.set_selection(expected_revision, selection)
            }
            result => result,
        }
    }
}

fn check_input_size(text: &str) -> Result<(), NativeHostError> {
    if text.len() > MAX_CLIPBOARD_BYTES {
        Err(clipboard_limit())
    } else {
        Ok(())
    }
}

fn clipboard_limit() -> NativeHostError {
    NativeHostError::LimitExceeded("clipboard payload exceeds 1 MiB".into())
}

fn invalid_import_caret() -> NativeHostError {
    NativeHostError::InvalidArgument("HTML importer returned an invalid scalar caret".into())
}

fn check_text_controls(text: &str) -> Result<(), NativeHostError> {
    if text
        .chars()
        .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\t'))
    {
        return Err(NativeHostError::Unsupported(
            "clipboard control characters are unsupported".into(),
        ));
    }
    Ok(())
}

/// The selected paragraphs have no control characters. Line breaks in the
/// exporter's whitespace-only text tokens are therefore formatting, not content.
/// Preserve ordinary spaces and attribute values, and leave external HTML alone.
fn compact_exported_html(html: &str) -> Result<Cow<'_, str>, NativeHostError> {
    let mut reader = Reader::from_str(html);
    let mut normalized: Option<String> = None;
    let mut copy_start = 0;
    loop {
        let event_start = reader.buffer_position() as usize;
        match reader.read_event().map_err(|_| {
            NativeHostError::Core(crate::HwpError::RenderError(
                "clipboard exporter returned invalid markup".into(),
            ))
        })? {
            Event::Text(text)
                if text.as_ref().contains('\n')
                    && text.as_ref().bytes().all(|byte| byte.is_ascii_whitespace()) =>
            {
                normalized
                    .get_or_insert_with(|| String::with_capacity(html.len()))
                    .push_str(&html[copy_start..event_start]);
                copy_start = reader.buffer_position() as usize;
            }
            Event::Eof => break,
            _ => {}
        }
    }
    match normalized {
        Some(mut normalized) => {
            normalized.push_str(&html[copy_start..]);
            Ok(Cow::Owned(normalized))
        }
        None => Ok(Cow::Borrowed(html)),
    }
}

/// A lexical admission pass, not an HTML sanitizer or a second importer. The
/// core silently drops some unsupported source objects (for example non-data
/// images), so checking only the resulting IR cannot detect that content loss.
/// Existing XML tokenization distinguishes quoted attributes, comments and
/// escaped text; HTML void tags and optional/mixed-case end tags need no XML
/// nesting validation here. The caller has already bounded input to 1 MiB.
fn prepare_body_html(html: &str) -> Result<Cow<'_, str>, NativeHostError> {
    let mut reader = Reader::from_str(html);
    reader.config_mut().check_end_names = false;
    reader.config_mut().allow_unmatched_ends = true;
    reader.config_mut().allow_dangling_amp = true;
    let mut without_comments: Option<String> = None;
    let mut copy_start = 0;
    loop {
        let event_start = reader.buffer_position() as usize;
        match reader.read_event().map_err(|_| {
            NativeHostError::Unsupported("clipboard HTML contains unrecognized markup".into())
        })? {
            Event::Start(tag) | Event::Empty(tag) => {
                let name = tag.local_name().as_ref().to_ascii_lowercase();
                if matches!(
                    name.as_bytes(),
                    b"img"
                        | b"picture"
                        | b"source"
                        | b"table"
                        | b"svg"
                        | b"math"
                        | b"object"
                        | b"embed"
                        | b"iframe"
                        | b"canvas"
                        | b"video"
                        | b"audio"
                        | b"form"
                        | b"input"
                        | b"select"
                        | b"textarea"
                        | b"button"
                        | b"hr"
                ) {
                    return Err(NativeHostError::Unsupported(
                        "clipboard HTML object and table import is unsupported".into(),
                    ));
                }
            }
            Event::Comment(_) => {
                // The core's tag scanner can mistake '>' inside a comment for
                // its end and insert the remaining '-->' as document text.
                without_comments
                    .get_or_insert_with(|| String::with_capacity(html.len()))
                    .push_str(&html[copy_start..event_start]);
                copy_start = reader.buffer_position() as usize;
            }
            Event::Eof => break,
            _ => {}
        }
    }
    match without_comments {
        Some(mut normalized) => {
            normalized.push_str(&html[copy_start..]);
            Ok(Cow::Owned(normalized))
        }
        None => Ok(Cow::Borrowed(html)),
    }
}

fn clipboard_selection_size(
    core: &DocumentCore,
    selection: &NativeTextSelection,
) -> Result<(usize, bool), NativeHostError> {
    let (start, end) = selection.ordered();
    let cell = !start.cell_path.is_empty();
    let paragraphs = core.native_text_container(start)?;
    let first = start.leaf_paragraph() as usize;
    let last = end.leaf_paragraph() as usize;
    let mut bytes = last - first;
    let mut empty_fragment = false;
    if bytes >= MAX_CLIPBOARD_PARAGRAPHS {
        return Err(NativeHostError::LimitExceeded(
            "clipboard paragraph limit exceeded".into(),
        ));
    }
    for (index, paragraph) in paragraphs.iter().enumerate().take(last + 1).skip(first) {
        // Protected cells can still be copied. Deletion checks protection for
        // both the selected cell and each of its ancestors.
        if cell && !paragraph.controls.is_empty() {
            return Err(NativeHostError::Unsupported(
                "clipboard cell text cannot include semantic controls".into(),
            ));
        }
        let from = if index == first {
            start.scalar_offset as usize
        } else {
            0
        };
        let count = if index == last {
            (end.scalar_offset as usize) - from
        } else {
            usize::MAX
        };
        let fragment_bytes =
            clipboard_fragment_size(&paragraph.text, from, count, MAX_CLIPBOARD_BYTES - bytes)?;
        bytes += fragment_bytes;
        empty_fragment |= fragment_bytes == 0;
    }
    Ok((bytes, empty_fragment))
}

fn clipboard_fragment_size(
    text: &str,
    from: usize,
    count: usize,
    max_bytes: usize,
) -> Result<usize, NativeHostError> {
    let mut bytes = 0;
    for ch in text.chars().skip(from).take(count) {
        if ch.is_control() && !matches!(ch, '\n' | '\t') {
            return Err(NativeHostError::Unsupported(
                "clipboard paragraph contains unsupported control characters".into(),
            ));
        }
        bytes += ch.len_utf8();
        if bytes > max_bytes {
            return Err(clipboard_limit());
        }
    }
    Ok(bytes)
}

fn check_imported_paragraphs(
    core: &DocumentCore,
    start: &NativeTextPosition,
    end: &NativeTextPosition,
) -> Result<(), NativeHostError> {
    NativeEditor::check_body_text_span(
        core,
        &NativeTextSelection {
            anchor: start.clone(),
            focus: end.clone(),
        },
    )?;
    for paragraph in &core.document().sections[start.section as usize].paragraphs
        [start.paragraph as usize..=end.paragraph as usize]
    {
        if paragraph.text.chars().any(char::is_control) {
            return Err(NativeHostError::Unsupported(
                "clipboard paragraph contains unsupported control characters".into(),
            ));
        }
    }
    Ok(())
}
