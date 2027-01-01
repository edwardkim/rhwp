//! Portable rich clipboard v1. Transport is a standalone reachable-resource
//! HWPX package. The OS format name carries the version; the ABI transfers bytes.
use super::{NativeClipboardPayload, MAX_CLIPBOARD_BYTES, MAX_CLIPBOARD_PARAGRAPHS};
use crate::document_core::native_interaction::{
    legacy_cell_path, NativeTextPosition, NativeTextSelection,
};
use crate::model::{
    control::Control,
    document::Document,
    identity::walk::{walk_ref, RefNode},
    shape::ShapeObject,
};
use crate::native_host::{
    editor::{NativeEditOutcome, NativeEditor},
    picture_object::NativePictureObjectAddress,
    table_object::can_edit_table,
    NativeDocumentSession, NativeHostError,
};
use crate::DocumentCore;
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Read};

pub const MAX_FRAGMENT_BYTES: usize = 16 * 1024 * 1024;
const MAX_EXPANDED_BYTES: u64 = 32 * 1024 * 1024;
const MAX_ENTRIES: usize = 2048;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum NativeClipboardSource {
    Text { selection: NativeTextSelection },
    Picture { address: NativePictureObjectAddress },
    Table { position: NativeTextPosition },
}

impl NativeClipboardSource {
    pub(crate) fn retained_bytes(&self) -> usize {
        let count = match self {
            Self::Text { selection } => selection
                .anchor
                .cell_path
                .capacity()
                .saturating_add(selection.focus.cell_path.capacity()),
            // 그림 주소는 본문 그림만 가리킨다.
            Self::Picture { .. } => 0,
            Self::Table { position } => position.cell_path.capacity(),
        };
        count.saturating_mul(std::mem::size_of::<
            crate::document_core::native_interaction::NativeCellPathEntry,
        >())
    }

    fn control(&self, core: &DocumentCore) -> Result<(NativeTextPosition, usize), NativeHostError> {
        let (position, index, table) = match self {
            Self::Picture { address } => (
                NativeTextPosition {
                    section: address.section,
                    paragraph: address.paragraph,
                    scalar_offset: 0,
                    inline_affinity: 0,
                    cell_path: Vec::new(),
                },
                address.control,
                false,
            ),
            Self::Table { position } => {
                core.validate_native_text_position(position)?;
                let mut owner = position.clone();
                let cell = owner
                    .cell_path
                    .pop()
                    .ok_or_else(|| invalid("table copy requires a cell address"))?;
                owner.scalar_offset = 0;
                owner.inline_affinity = 0;
                (owner, cell.control, true)
            }
            Self::Text { .. } => return Err(invalid("copy requires an object address")),
        };
        let paragraph = core.native_text_paragraph(&position)?;
        let object = paragraph
            .controls
            .get(index as usize)
            .ok_or_else(|| invalid("clipboard object is missing"))?;
        let matches = if table {
            matches!(object, Control::Table(_))
        } else {
            matches!(object, Control::Picture(_))
                || matches!(object, Control::Shape(s) if matches!(s.as_ref(), ShapeObject::Picture(_)))
        };
        if !matches {
            return Err(invalid("clipboard object type changed"));
        }
        Ok((position, index as usize))
    }
}

fn invalid(message: &str) -> NativeHostError {
    NativeHostError::InvalidArgument(message.into())
}
fn limit() -> NativeHostError {
    NativeHostError::LimitExceeded("rich clipboard size or entry limit exceeded".into())
}

impl NativeDocumentSession {
    pub fn copy_fragment(
        &self,
        revision: u64,
        source: &NativeClipboardSource,
    ) -> Result<(NativeClipboardPayload, Vec<u8>), NativeHostError> {
        self.check_revision(revision)?;
        let core = self.document();
        let (section, paragraphs, plain_text) = match source {
            NativeClipboardSource::Text { selection } => {
                let paragraphs = core.selected_fragment_paragraphs(selection)?;
                let mut text = String::new();
                for (index, paragraph) in paragraphs.iter().enumerate() {
                    let additional = paragraph.text.len() + usize::from(index != 0);
                    if additional > MAX_CLIPBOARD_BYTES - text.len() {
                        return Err(limit());
                    }
                    if index != 0 {
                        text.push('\n');
                    }
                    text.push_str(&paragraph.text);
                }
                (selection.anchor.section as usize, paragraphs, text)
            }
            _ => {
                let (owner, index) = source.control(core)?;
                DocumentCore::check_fragment_clone_size(std::slice::from_ref(
                    core.native_text_paragraph(&owner)?,
                ))?;
                let copied = core.copy_control_data(
                    owner.section as usize,
                    owner.paragraph as usize,
                    &legacy_cell_path(&owner.cell_path),
                    index,
                )?;
                (owner.section as usize, copied.paragraphs, copied.plain_text)
            }
        };
        let html = if paragraphs
            .iter()
            .all(|p| p.controls.is_empty() && !p.text.is_empty())
        {
            let mut output = String::new();
            for paragraph in &paragraphs {
                let part = core.paragraph_to_html(paragraph, None, None);
                if part.len() > MAX_CLIPBOARD_BYTES.saturating_sub(plain_text.len() + output.len())
                {
                    output.clear();
                    break;
                }
                output.push_str(&part);
            }
            (!output.is_empty()).then_some(output)
        } else {
            None
        };
        let bytes = core.export_clipboard_fragment(section, paragraphs)?;
        if bytes.len() > MAX_FRAGMENT_BYTES {
            return Err(limit());
        }
        Ok((NativeClipboardPayload { plain_text, html }, bytes))
    }
}

fn decode(bytes: &[u8]) -> Result<Document, NativeHostError> {
    if bytes.len() > MAX_FRAGMENT_BYTES {
        return Err(limit());
    }
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|_| invalid("invalid clipboard HWPX package"))?;
    if zip.len() > MAX_ENTRIES {
        return Err(limit());
    }
    let mut remaining = MAX_EXPANDED_BYTES;
    for index in 0..zip.len() {
        let entry = zip
            .by_index(index)
            .map_err(|_| invalid("invalid clipboard HWPX entry"))?;
        let size = entry.size();
        if size > remaining {
            return Err(limit());
        }
        // Check the decompressed count as well as the central directory before
        // handing the package to the normal HWPX parser and lazy image readers.
        let read = std::io::copy(&mut entry.take(size + 1), &mut std::io::sink())
            .map_err(|_| invalid("invalid compressed clipboard HWPX entry"))?;
        if read != size {
            return Err(invalid("clipboard package length mismatch"));
        }
        remaining -= read;
    }
    let source = crate::parser::hwpx::parse_hwpx(bytes)
        .map_err(|e| NativeHostError::InvalidArgument(e.to_string()))?;
    if source.sections.len() != 1
        || source.sections[0].paragraphs.is_empty()
        || source.sections[0].paragraphs.len() > MAX_CLIPBOARD_PARAGRAPHS
    {
        return Err(invalid(
            "clipboard requires a single section of 1 to 256 paragraphs",
        ));
    }
    Ok(source)
}

pub(super) fn check_destination(
    core: &DocumentCore,
    selection: &NativeTextSelection,
) -> Result<(), NativeHostError> {
    NativeEditor::validate_selection(core, selection)?;
    let (start, end) = selection.ordered();
    core.native_editable_text_paragraph(start)?;
    core.native_editable_text_paragraph(end)?;
    let first = start.leaf_paragraph() as usize;
    let last = end.leaf_paragraph() as usize;
    let paragraphs = &core.native_text_container(start)?[first..=last];
    DocumentCore::check_fragment_clone_size(paragraphs)?;
    if paragraphs.iter().skip(1).any(|paragraph| {
        paragraph
            .controls
            .iter()
            .any(|c| matches!(c, Control::SectionDef(_) | Control::ColumnDef(_)))
    }) {
        return Err(NativeHostError::Unsupported(
            "clipboard cannot remove a section or column boundary".into(),
        ));
    }
    NativeEditor::check_spanning_deletion(core, start, end)?;
    if start != end {
        let selected = core.selected_fragment_paragraphs(selection)?;
        let mut locked = false;
        let Ok(()) = walk_ref(&selected, &crate::storage::Unbounded, |node| {
            locked |= match node {
                RefNode::Control(Control::Table(t)) => !can_edit_table(t),
                RefNode::Control(Control::Picture(p)) => p.common.locked,
                RefNode::Shape(s) => s.common().locked,
                _ => false,
            };
            Ok(())
        });
        if locked {
            return Err(NativeHostError::Unsupported(
                "protected clipboard content cannot be removed".into(),
            ));
        }
    }
    Ok(())
}

impl NativeEditor {
    /// Delete the exact range or object that the host already published. A
    /// selection-only UI change does not redirect a delayed cut.
    pub fn remove_fragment(
        &mut self,
        revision: u64,
        source: NativeClipboardSource,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.check_edit_ready(revision)?;
        match source {
            NativeClipboardSource::Text { selection } => {
                if selection.anchor == selection.focus {
                    return Err(invalid("cut requires a selection"));
                }
                check_destination(self.session().document(), &selection)?;
                self.edit_explicit_ranges_transaction(revision, |core| {
                    Ok(core.splice_clipboard_fragment(&selection, Vec::new())?)
                })
            }
            NativeClipboardSource::Table { position } => {
                self.delete_table_object(revision, position)
            }
            NativeClipboardSource::Picture { address } => {
                self.delete_picture_object(revision, address)
            }
        }
    }

    pub fn paste_fragment(
        &mut self,
        revision: u64,
        bytes: &[u8],
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.check_edit_ready(revision)?;
        let selection = self.selection().clone();
        check_destination(self.session().document(), &selection)?;
        let mut source = decode(bytes)?;
        let paragraphs = std::mem::take(&mut source.sections[0].paragraphs);
        self.edit_explicit_ranges_transaction(revision, |core| {
            let inserted = core.import_clipboard_fragment(&source, paragraphs)?;
            Ok(core.splice_clipboard_fragment(&selection, inserted)?)
        })
    }
}
