//! One native document owner on a dedicated worker thread.
//!
//! The owner dequeues commands in FIFO order. A background export takes its
//! snapshot at that point and completes independently. Other commands, including
//! edits and save acknowledgements, still complete in FIFO order.
//! Only renders are coalesced: a newer accepted render supersedes older renders,
//! and receipt suppresses frames from a document, revision, font or layout
//! generation that has since changed. Every accepted request retains one completion credit until
//! receipt, so an unread completion cannot make the worker block or lose edits.
//!
//! Limits cover outstanding request count and retained input/output byte buffers,
//! not the expanded document, editor snapshots, serializer reports or Skia working
//! memory. Hosts must also bound runtime count and their own received buffers.
//! Cancellation covers queued commands, executing renders between stages or
//! tiles, read-only recovery exports until completion, background exports until
//! publication, and opens until document replacement. A viewport open also checks
//! cancellation between layout batches. `close`/Drop discard queued work and unread completions without
//! joining, and stop rendering at the next boundary. An active synchronous
//! parse/serialization/Skia call finishes on its owner thread before its document
//! and memory are released. No running native call is forcibly interrupted.

use std::collections::HashMap;
use std::fmt;
use std::sync::atomic::{AtomicU64, AtomicU8, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TryRecvError, TrySendError};
use std::sync::{Arc, Mutex, Weak};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde::{Deserialize, Serialize};

pub use crate::diagnostics::open_timings::NativeOpenTimings;

use super::accessibility::{NativeAccessibilityRequest, NativeAccessibilitySnapshot};
use super::clipboard::{
    NativeClipboardPayload, NativeClipboardSource, MAX_CLIPBOARD_BYTES, MAX_FRAGMENT_BYTES,
    MAX_HTML_OBJECT_BYTES,
};
use super::commands::{
    NativeCommandOutcome, NativeEditCommand, NativeImeContext, NativeSelectionFormatting,
    MAX_EQUATION_SCRIPT_BYTES,
};
use super::editable_object::{NativeEditableObject, NativeEquationPatch, NativeObjectAddress};
use super::editor::ime_edit::{NativeImeEdit, NativeImeEditContext, NativeImeReplacement};
use super::editor::{NativeEditOutcome, NativeEditor};
use super::page_border_fill::NativePageBorderFill;
use super::page_setup::NativePageSetup;
use super::paragraph_style::NativeParagraphStyles;
use super::picture_object::{NativePictureObject, NativePictureObjectAddress, MAX_PICTURE_BYTES};
use super::render_snapshot::{NativeRenderSnapshot, NativeRenderSnapshotLimits};
use super::save::NativeSaveCaretPolicy;
use super::save::{NativeSaveFormat, NativeSaveStatus, NativeSaveToken, PreparedSave};
use super::search::{NativeReplaceAllResult, NativeSearchRequest, NativeSearchResult};
use super::table_cell_selection::{
    NativeCellGridRange, NativeTableCellMove, NativeTableCellPoint, NativeTableCellSelection,
    CELL_SELECTION_RESERVATION, CELL_SUMMARY_RESERVATION,
};
use super::table_object::NativeTableObject;
use super::watermark_edit::NativeWatermark;
use super::NativePageSize;
use super::{
    NativeDocumentSession, NativeFrame, NativeHostError, NativePdfImportLayout, MAX_DOCUMENT_BYTES,
    MAX_FRAME_PIXELS,
};
use crate::document_core::native_interaction::{
    NativeCaretRect, NativeCellPathEntry, NativeHitTest, NativeSelectionRect, NativeTextPosition,
    NativeTextSelection, NATIVE_CELL_PATH_MAX_DEPTH,
};
use crate::renderer::raster_pixels::RasterRegion;
use crate::serializer::ContentLossReport;

mod request_phase;
mod worker;

use request_phase::RequestPhase;
use worker::worker_loop;

const MAX_OUTSTANDING: usize = 16;
pub const MAX_LIVE_PDF_PAGES: u32 = 32;
pub const MAX_LIVE_PDF_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_DOCUMENT_MARKUP_BYTES: usize = 32 * 1024 * 1024;
// Reserve text, structural addresses/keys and optional geometry, including Vec
// and String allocator slack. Actual retained allocations are checked below.
const ACCESSIBILITY_RESERVATION_BYTES: usize = 8 * 1024 * 1024;
const RUNNING: u8 = 0;
const CLOSING: u8 = 1;
const CLOSED: u8 = 2;
const FAILED: u8 = 3;
static NEXT_REQUEST_ID: AtomicU64 = AtomicU64::new(1);

/// Process-unique, never reused. A reconstructed ID grants no authority unless
/// it matches a live request/document in this runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NativeRequestId(u64);

impl NativeRequestId {
    pub fn as_u64(self) -> u64 {
        self.0
    }
    pub fn from_raw(value: u64) -> Self {
        Self(value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeRuntimeTarget {
    pub document_id: NativeRequestId,
    pub revision: u64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeRuntimeConfig {
    /// Includes queued, executing and completed-but-unread requests (1..=16).
    pub max_outstanding: usize,
    /// Aggregate buffer reservations (1..=128 MiB). Renders reserve their exact
    /// enclosing RGBA output size. Synchronous saves and recovery exports each
    /// reserve 128 MiB, copy/cut 1 MiB, accessibility 8 MiB and PageSizes 16 bytes
    /// per page before acceptance.
    /// PDF and background saves reserve the caller's capped output budget. Render snapshot
    /// input estimates are charged after the bounded query, with its ceiling clamped to this
    /// quota. These estimates exclude transient layout/native memory and RSS.
    pub max_pending_bytes: usize,
}

impl Default for NativeRuntimeConfig {
    fn default() -> Self {
        Self {
            max_outstanding: 4,
            max_pending_bytes: MAX_DOCUMENT_BYTES,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeRuntimeRegion {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl From<NativeRuntimeRegion> for RasterRegion {
    fn from(region: NativeRuntimeRegion) -> Self {
        Self {
            x: region.x,
            y: region.y,
            width: region.width,
            height: region.height,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeMarkupFormat {
    Html,
    WordHtml,
    Docx,
}

/// Typed transport commands; no engine or renderer crosses the thread boundary.
/// New and all open commands replace a document only when `replace` names its exact
/// current revision. Passing that target explicitly discards its unsaved state.
#[derive(Serialize, Deserialize)]
#[serde(
    tag = "op",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum NativeRuntimeCommand {
    New {
        replace: Option<NativeRuntimeTarget>,
    },
    Open {
        replace: Option<NativeRuntimeTarget>,
        bytes: Vec<u8>,
        password: Option<Vec<u8>>,
        /// Requires PDF bytes. None keeps the format auto-detection.
        pdf_layout: Option<NativePdfImportLayout>,
    },
    /// Publish the first ready pages, then continue layout on the idle owner
    /// thread. Query Info or the observer for progress. The FFI takes binary
    /// input through its dedicated open operation.
    #[serde(skip)]
    OpenViewport {
        replace: Option<NativeRuntimeTarget>,
        bytes: Vec<u8>,
        password: Option<Vec<u8>>,
    },
    OpenRecovery {
        replace: Option<NativeRuntimeTarget>,
        bytes: Vec<u8>,
    },
    Info {},
    ExecuteCommand {
        target: NativeRuntimeTarget,
        command: NativeEditCommand,
    },
    #[serde(skip)]
    InsertPicture {
        target: NativeRuntimeTarget,
        bytes: Vec<u8>,
    },
    EditableObjectAt {
        target: NativeRuntimeTarget,
        page: u32,
        x: f64,
        y: f64,
    },
    ExportPictureOriginal {
        target: NativeRuntimeTarget,
        address: NativePictureObjectAddress,
        max_output_bytes: Option<usize>,
    },
    PictureObjectAt {
        target: NativeRuntimeTarget,
        page: u32,
        x: f64,
        y: f64,
    },
    PictureObject {
        target: NativeRuntimeTarget,
        page: u32,
        address: NativePictureObjectAddress,
    },
    SelectionFormatting {
        target: NativeRuntimeTarget,
        font_generation: u64,
        selection: NativeTextSelection,
    },
    ParagraphStyles {
        target: NativeRuntimeTarget,
        selection: NativeTextSelection,
    },
    /// Read-only details for editor menus and dialogs.
    DocumentQuery {
        target: NativeRuntimeTarget,
        query: super::document_query::NativeDocumentQuery,
    },
    PageBorderFill {
        target: NativeRuntimeTarget,
        page: u32,
    },
    Watermark {
        target: NativeRuntimeTarget,
        page: u32,
    },
    PageSetup {
        target: NativeRuntimeTarget,
        page: Option<u32>,
        section: Option<u32>,
    },
    TableObject {
        target: NativeRuntimeTarget,
        position: NativeTextPosition,
        page: u32,
    },
    TextShape {
        target: NativeRuntimeTarget,
        selection: NativeTextSelection,
        #[serde(default)]
        cell_block: bool,
        #[serde(default)]
        cells: Vec<u32>,
    },
    TableCellAppearance {
        target: NativeRuntimeTarget,
        selection: NativeTextSelection,
        #[serde(default)]
        all: bool,
        #[serde(default)]
        cells: Vec<u32>,
    },
    TableCellSelection {
        target: NativeRuntimeTarget,
        font_generation: u64,
        page: u32,
        anchor: Option<NativeTextPosition>,
        focus: Option<NativeTextPosition>,
        point: Option<NativeTableCellPoint>,
        outer_border_tolerance: Option<f64>,
        grid_range: Option<NativeCellGridRange>,
        #[serde(default)]
        summary_only: bool,
        movement: Option<NativeTableCellMove>,
        #[serde(default)]
        extend: bool,
        #[serde(default)]
        all: bool,
        #[serde(default)]
        cells: Vec<u32>,
    },
    SystemFontFamilies {
        target: NativeRuntimeTarget,
    },
    ImeContext {
        target: NativeRuntimeTarget,
    },
    ImeEditContext {
        target: NativeRuntimeTarget,
    },
    ApplyImeEdit {
        target: NativeRuntimeTarget,
        expected: Box<NativeImeEditContext>,
        edit: NativeImeEdit,
    },
    CopyFragment {
        target: NativeRuntimeTarget,
        source: NativeClipboardSource,
    },
    RemoveFragment {
        target: NativeRuntimeTarget,
        source: NativeClipboardSource,
    },
    #[serde(skip_deserializing)]
    PasteFragment {
        target: NativeRuntimeTarget,
        bytes: Vec<u8>,
    },
    CopySelection {
        target: NativeRuntimeTarget,
    },
    CutSelection {
        target: NativeRuntimeTarget,
    },
    PasteText {
        target: NativeRuntimeTarget,
        text: String,
    },
    PasteHtml {
        target: NativeRuntimeTarget,
        html: String,
    },
    /// Paste HTML with its tables and embedded pictures into the current text.
    PasteHtmlObjects {
        target: NativeRuntimeTarget,
        html: String,
    },
    /// Read-only snapshot of this exact document revision. Selection comes from
    /// the current editor at execution time; a viewer has no selection. No
    /// command changes the editor selection to satisfy an accessibility query.
    Accessibility {
        target: NativeRuntimeTarget,
        request: NativeAccessibilityRequest,
    },
    /// Skip this many selectable matches at one unchanged revision.
    SearchTextPage {
        target: NativeRuntimeTarget,
        request: NativeSearchRequest,
        offset: usize,
    },
    SearchText {
        target: NativeRuntimeTarget,
        request: NativeSearchRequest,
    },
    ReplaceAllMatches {
        target: NativeRuntimeTarget,
        request: NativeSearchRequest,
        text: String,
    },
    /// Export only owned immutable inputs. The worker clamps the input ceiling
    /// to its byte quota and charges the actual estimate before completion.
    ExportRenderSnapshot {
        target: NativeRuntimeTarget,
        font_generation: u64,
        page: u32,
        #[serde(with = "snapshot_profile")]
        profile: crate::paint::RenderProfile,
        #[serde(default)]
        limits: NativeRenderSnapshotLimits,
    },
    PageSize {
        target: NativeRuntimeTarget,
        page: u32,
    },
    PageSizes {
        target: NativeRuntimeTarget,
        first_page: u32,
        page_count: u32,
    },
    /// `page` picks the page of a header or footer that is drawn on many pages.
    CaretRect {
        target: NativeRuntimeTarget,
        position: NativeTextPosition,
        #[serde(default)]
        page: Option<u32>,
    },
    HitTest {
        target: NativeRuntimeTarget,
        page: u32,
        x: f64,
        y: f64,
        /// Enter header and footer text. The default leaves both areas inert.
        #[serde(default)]
        header_footer: bool,
        /// Keep the hit inside the header, footer or note of this position.
        #[serde(default)]
        within: Option<NativeTextPosition>,
    },
    SelectionRects {
        target: NativeRuntimeTarget,
        selection: NativeTextSelection,
        #[serde(default)]
        page: Option<u32>,
    },
    CloseDocument {
        target: NativeRuntimeTarget,
    },
    /// Print the designated live revision. The caller publishes the owned PDF.
    ExportPdfBackground {
        target: NativeRuntimeTarget,
        font_generation: u64,
        first_page: u32,
        page_count: u32,
        max_output_bytes: usize,
        /// Include structure tags and the reading order.
        #[serde(default)]
        tagged: bool,
    },
    /// Synchronous compatibility export. Limited to MAX_LIVE_PDF_PAGES.
    ExportPdf {
        target: NativeRuntimeTarget,
        font_generation: u64,
        first_page: u32,
        page_count: u32,
        max_output_bytes: usize,
        /// Include structure tags and the reading order.
        #[serde(default)]
        tagged: bool,
    },
    /// Export the live revision as HTML, Word-compatible HTML, or a DOCX package.
    ExportDocumentMarkup {
        target: NativeRuntimeTarget,
        format: NativeMarkupFormat,
        max_output_bytes: usize,
    },
    RenderRegion {
        target: NativeRuntimeTarget,
        font_generation: u64,
        page: u32,
        region: NativeRuntimeRegion,
        scale: f64,
    },
    /// Temporary page-local overlay for recently edited text.
    RenderPatch {
        target: NativeRuntimeTarget,
        font_generation: u64,
        page: u32,
        region: NativeRuntimeRegion,
        scale: f64,
    },
    /// Fixed-grid tiles for interactive viewports; not the exact full-page crop API.
    RenderTiledRegion {
        target: NativeRuntimeTarget,
        font_generation: u64,
        page: u32,
        region: NativeRuntimeRegion,
        scale: f64,
    },
    /// Release rebuildable document, raster and renderer caches on the owner thread.
    ClearCaches {
        target: NativeRuntimeTarget,
    },
    /// Combined full-page and tile raster retention, separate from renderer resources.
    SetRasterCacheLimit {
        target: NativeRuntimeTarget,
        max_bytes: usize,
    },
    RasterCacheStats {
        target: NativeRuntimeTarget,
    },
    BeginEdit {
        target: NativeRuntimeTarget,
        selection: NativeTextSelection,
    },
    SetSelection {
        target: NativeRuntimeTarget,
        selection: NativeTextSelection,
    },
    Replace {
        target: NativeRuntimeTarget,
        text: String,
    },
    /// Replace a caller-named range, preserving the live selection for undo.
    ReplaceRange {
        target: NativeRuntimeTarget,
        selection: NativeTextSelection,
        text: String,
    },
    BeginComposition {
        target: NativeRuntimeTarget,
    },
    /// Compose over the character after a collapsed caret.
    BeginOverwriteComposition {
        target: NativeRuntimeTarget,
    },
    UpdateComposition {
        target: NativeRuntimeTarget,
        composition_id: u64,
        text: String,
    },
    CommitComposition {
        target: NativeRuntimeTarget,
        composition_id: u64,
    },
    CancelComposition {
        target: NativeRuntimeTarget,
        composition_id: u64,
    },
    Undo {
        target: NativeRuntimeTarget,
    },
    Redo {
        target: NativeRuntimeTarget,
    },
    /// Serialize the current document without creating or replacing a save token.
    /// This uses the stored caret and requires a committed (non-IME) state.
    ExportRecoverySnapshot {
        target: NativeRuntimeTarget,
        format: NativeSaveFormat,
    },
    PrepareSave {
        target: NativeRuntimeTarget,
        format: NativeSaveFormat,
    },
    /// Serialize a frozen revision off the owner thread. Leave room in
    /// max_pending_bytes for input and frame completions while exporting.
    PrepareSaveBackground {
        target: NativeRuntimeTarget,
        format: NativeSaveFormat,
        max_output_bytes: usize,
    },
    AcknowledgeSave {
        document_id: NativeRequestId,
        token: NativeSaveToken,
    },
    CancelSave {
        document_id: NativeRequestId,
        token: NativeSaveToken,
    },
}

// Do not print document bytes, passwords or editor text through submit errors.
impl fmt::Debug for NativeRuntimeCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NativeRuntimeCommand { payload redacted }")
    }
}

impl NativeRuntimeCommand {
    fn is_background(&self) -> bool {
        matches!(
            self,
            Self::PrepareSaveBackground { .. } | Self::ExportPdfBackground { .. }
        )
    }

    fn is_render(&self) -> bool {
        matches!(
            self,
            Self::RenderRegion { .. } | Self::RenderPatch { .. } | Self::RenderTiledRegion { .. }
        )
    }

    fn byte_reservation(&self) -> Result<usize, NativeRuntimeError> {
        if let Self::ExportRenderSnapshot { limits, .. } = self {
            limits
                .validate()
                .map_err(|_| NativeRuntimeError::InvalidArgument)?;
            return Ok(0);
        }
        if let Self::ExportDocumentMarkup {
            max_output_bytes, ..
        } = self
        {
            if !(1..=MAX_DOCUMENT_MARKUP_BYTES).contains(max_output_bytes) {
                return Err(NativeRuntimeError::InvalidArgument);
            }
            return Ok(*max_output_bytes);
        }
        if let Self::ExportPictureOriginal {
            max_output_bytes,
            address,
            ..
        } = self
        {
            if !(1..=MAX_DOCUMENT_BYTES).contains(&max_output_bytes.unwrap_or(MAX_DOCUMENT_BYTES)) {
                return Err(NativeRuntimeError::InvalidArgument);
            }
            // The worker grows this reservation before loading the embedded bytes.
            return Ok(address.retained_bytes());
        }
        if let Self::ExportPdfBackground {
            first_page,
            page_count,
            max_output_bytes,
            ..
        }
        | Self::ExportPdf {
            first_page,
            page_count,
            max_output_bytes,
            ..
        } = self
        {
            if *page_count == 0
                || (!self.is_background() && *page_count > MAX_LIVE_PDF_PAGES)
                || first_page.checked_add(*page_count).is_none()
                || !(1..=MAX_LIVE_PDF_BYTES).contains(max_output_bytes)
            {
                return Err(NativeRuntimeError::InvalidArgument);
            }
            return Ok(if cfg!(feature = "native-skia") {
                *max_output_bytes
            } else {
                0
            });
        }
        if let Self::RenderRegion { region, scale, .. }
        | Self::RenderPatch { region, scale, .. }
        | Self::RenderTiledRegion { region, scale, .. } = self
        {
            NativeDocumentSession::check_scale(*scale)
                .map_err(|_| NativeRuntimeError::InvalidArgument)?;
            let options = crate::renderer::layer_renderer::RasterRenderOptions::default();
            let (dimension, pixels) = if matches!(self, Self::RenderPatch { .. }) {
                (super::MAX_PATCH_DIMENSION, super::MAX_PATCH_PIXELS)
            } else {
                (options.max_dimension, MAX_FRAME_PIXELS)
            };
            return RasterRegion::from(*region)
                .pixel_window(*scale, dimension, pixels)
                .map(|window| window.output_bytes)
                .map_err(|_| NativeRuntimeError::InvalidArgument);
        }
        let selection_bytes = |selection: &NativeTextSelection| {
            selection
                .anchor
                .cell_path
                .capacity()
                .checked_add(selection.focus.cell_path.capacity())?
                .checked_mul(std::mem::size_of::<
                    crate::document_core::native_interaction::NativeCellPathEntry,
                >())
        };
        // A move can change a body address to a cell path. Cover the result before
        // mutating the document, even when the caller supplied an empty path.
        let picture_path_bytes =
            NATIVE_CELL_PATH_MAX_DEPTH * std::mem::size_of::<NativeCellPathEntry>();
        let bytes = match self {
            Self::PictureObjectAt { .. } => Some(picture_path_bytes),
            Self::PictureObject { address, .. }
            | Self::ExecuteCommand {
                command:
                    NativeEditCommand::MovePictureObject {
                        picture: address, ..
                    },
                ..
            } => Some(address.retained_bytes().max(picture_path_bytes)),
            Self::ExecuteCommand {
                command:
                    NativeEditCommand::UpdatePictureObject { picture, .. }
                    | NativeEditCommand::DeletePictureObject { picture },
                ..
            } => Some(picture.retained_bytes()),
            Self::ExecuteCommand {
                command:
                    NativeEditCommand::ResizePictureObject {
                        picture,
                        description,
                        ..
                    },
                ..
            } => picture
                .retained_bytes()
                .checked_add(description.as_ref().map_or(0, String::capacity)),
            Self::TableCellSelection {
                summary_only,
                anchor,
                focus,
                cells,
                ..
            } => {
                let paths = [anchor, focus]
                    .into_iter()
                    .flatten()
                    .map(|p| p.cell_path.capacity())
                    .try_fold(0usize, usize::checked_add);
                paths
                    .and_then(|n| {
                        n.checked_mul(std::mem::size_of::<
                            crate::document_core::native_interaction::NativeCellPathEntry,
                        >())
                    })
                    .and_then(|n| {
                        n.checked_add(cells.capacity().checked_mul(std::mem::size_of::<u32>())?)
                    })
                    .map(|n| {
                        n.max(if *summary_only {
                            CELL_SUMMARY_RESERVATION
                        } else {
                            CELL_SELECTION_RESERVATION
                        })
                    })
            }
            Self::ExecuteCommand {
                command: NativeEditCommand::SetPageBorderFill { properties, .. },
                ..
            } => Some(super::commands::property_bytes(properties)),
            Self::TextShape {
                selection, cells, ..
            }
            | Self::TableCellAppearance {
                selection, cells, ..
            } => selection_bytes(selection).and_then(|n| {
                n.checked_add(cells.capacity().checked_mul(std::mem::size_of::<u32>())?)
            }),
            Self::ExecuteCommand {
                command:
                    NativeEditCommand::FormatTableCells {
                        selection,
                        cells,
                        properties,
                        ..
                    },
                ..
            } => selection_bytes(selection)
                .and_then(|n| {
                    n.checked_add(cells.capacity().checked_mul(std::mem::size_of::<u32>())?)
                })
                .and_then(|n| n.checked_add(super::commands::property_bytes(properties))),
            Self::ExecuteCommand {
                command:
                    NativeEditCommand::FormatTextShape {
                        selection,
                        cells,
                        paragraph,
                        character,
                        ..
                    },
                ..
            } => selection_bytes(selection)
                .and_then(|n| {
                    n.checked_add(cells.capacity().checked_mul(std::mem::size_of::<u32>())?)
                })
                .and_then(|n| n.checked_add(super::commands::property_bytes(paragraph)))
                .and_then(|n| n.checked_add(super::commands::property_bytes(character))),
            Self::InsertPicture { bytes, .. } => {
                if bytes.len() > MAX_PICTURE_BYTES {
                    return Err(NativeRuntimeError::InvalidArgument);
                }
                Some(bytes.capacity())
            }
            Self::Open {
                bytes, password, ..
            }
            | Self::OpenViewport {
                bytes, password, ..
            } => bytes
                .capacity()
                .checked_add(password.as_ref().map_or(0, Vec::capacity)),
            Self::OpenRecovery { bytes, .. } => Some(bytes.capacity()),
            Self::ExecuteCommand {
                command:
                    NativeEditCommand::InsertEquation { script, .. }
                    | NativeEditCommand::UpdateEquationObject {
                        properties:
                            NativeEquationPatch {
                                script: Some(script),
                                ..
                            },
                        ..
                    },
                ..
            } => Some(script.capacity()),
            Self::ExecuteCommand {
                command: NativeEditCommand::SetFormControl { form, change },
                ..
            } => form
                .retained_bytes()
                .checked_add(change.text.as_ref().map_or(0, String::capacity)),
            Self::ExecuteCommand {
                command: NativeEditCommand::SetWatermark { text, .. },
                ..
            }
            | Self::Replace { text, .. }
            | Self::UpdateComposition { text, .. }
            | Self::PasteText { text, .. } => Some(text.capacity()),
            Self::PasteHtml { html, .. } => Some(html.capacity()),
            Self::PasteHtmlObjects { html, .. } => {
                if html.len() > MAX_HTML_OBJECT_BYTES {
                    return Err(NativeRuntimeError::InvalidArgument);
                }
                Some(html.capacity())
            }
            Self::CopyFragment { source, .. } => source
                .retained_bytes()
                .checked_add(MAX_FRAGMENT_BYTES + MAX_CLIPBOARD_BYTES),
            Self::RemoveFragment { source, .. } => Some(source.retained_bytes()),
            Self::PasteFragment { bytes, .. } => {
                if bytes.len() > MAX_FRAGMENT_BYTES {
                    return Err(NativeRuntimeError::InvalidArgument);
                }
                Some(bytes.capacity())
            }
            Self::CopySelection { .. } | Self::CutSelection { .. } => Some(MAX_CLIPBOARD_BYTES),
            Self::BeginEdit { selection, .. }
            | Self::SetSelection { selection, .. }
            | Self::SelectionFormatting { selection, .. }
            | Self::ParagraphStyles { selection, .. } => selection_bytes(selection),
            Self::ReplaceRange {
                selection, text, ..
            } => selection_bytes(selection).and_then(|bytes| bytes.checked_add(text.capacity())),
            Self::CaretRect { position, .. } | Self::TableObject { position, .. } => position
                .cell_path
                .capacity()
                .checked_mul(std::mem::size_of::<
                    crate::document_core::native_interaction::NativeCellPathEntry,
                >()),
            Self::SelectionRects { selection, .. } => {
                selection_bytes(selection).map(|input| input.max(1024 * 1024))
            }
            Self::DocumentQuery { .. } => Some(super::document_query::MAX_DOCUMENT_QUERY_BYTES),
            Self::HitTest { within, .. } => within.as_ref().map_or(Some(0), |position| {
                position
                    .cell_path
                    .capacity()
                    .checked_mul(std::mem::size_of::<
                        crate::document_core::native_interaction::NativeCellPathEntry,
                    >())
            }),
            Self::EditableObjectAt { .. } => Some(MAX_EQUATION_SCRIPT_BYTES),
            Self::PrepareSave { .. } | Self::ExportRecoverySnapshot { .. } => {
                Some(MAX_DOCUMENT_BYTES)
            }
            Self::PrepareSaveBackground {
                max_output_bytes, ..
            } => {
                if !(1..=MAX_DOCUMENT_BYTES).contains(max_output_bytes) {
                    return Err(NativeRuntimeError::InvalidArgument);
                }
                Some(*max_output_bytes)
            }
            Self::ImeContext { .. } | Self::ImeEditContext { .. } => Some(64 * 1024),
            Self::ApplyImeEdit { expected, edit, .. } => {
                let replacement_bytes = match edit {
                    NativeImeEdit::Continue { replacement, .. } => {
                        Some(replacement.text.capacity())
                    }
                    NativeImeEdit::Commit {
                        replacement,
                        preedit,
                        ..
                    } => replacement.text.capacity().checked_add(
                        preedit
                            .as_ref()
                            .map_or(0, |preview| preview.replacement.text.capacity()),
                    ),
                    NativeImeEdit::CommitBatch { replacements, .. } => replacements
                        .capacity()
                        .checked_mul(std::mem::size_of::<NativeImeReplacement>())
                        .and_then(|bytes| {
                            replacements.iter().try_fold(bytes, |total, replacement| {
                                total.checked_add(replacement.text.capacity())
                            })
                        }),
                };
                expected
                    .context
                    .text
                    .capacity()
                    .checked_add(expected.context.selected_text.capacity())
                    .and_then(|bytes| bytes.checked_add(selection_bytes(&expected.selection)?))
                    .and_then(|bytes| {
                        bytes.checked_add(
                            expected.context.position.cell_path.capacity().checked_mul(
                                std::mem::size_of::<
                                    crate::document_core::native_interaction::NativeCellPathEntry,
                                >(),
                            )?,
                        )
                    })
                    .and_then(|bytes| bytes.checked_add(replacement_bytes?))
            }
            Self::Accessibility { .. } => Some(ACCESSIBILITY_RESERVATION_BYTES),
            Self::PageSizes {
                first_page,
                page_count,
                ..
            } => {
                super::page_sizes_end(*first_page, *page_count)
                    .ok_or(NativeRuntimeError::InvalidArgument)?;
                (*page_count as usize).checked_mul(std::mem::size_of::<NativePageSize>())
            }
            Self::SearchText { request, .. } | Self::SearchTextPage { request, .. } => {
                request
                    .validate()
                    .map_err(|_| NativeRuntimeError::InvalidArgument)?;
                request.reservation_bytes()
            }
            Self::ReplaceAllMatches { request, text, .. } => {
                request
                    .validate_for_replace()
                    .map_err(|_| NativeRuntimeError::InvalidArgument)?;
                request
                    .reservation_bytes()
                    .and_then(|bytes| bytes.checked_add(text.capacity()))
            }
            _ => Some(0),
        };
        bytes.ok_or(NativeRuntimeError::ByteCapacity)
    }
}

mod snapshot_profile {
    use crate::paint::RenderProfile;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(
        profile: &RenderProfile,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(super::super::render_snapshot::profile_name(*profile))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<RenderProfile, D::Error> {
        let value = String::deserialize(deserializer)?;
        RenderProfile::parse(&value)
            .ok_or_else(|| serde::de::Error::custom("invalid render snapshot profile"))
    }
}

/// Published page range of a single live revision. A larger range alone
/// does not invalidate a previously rendered page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeRuntimeLayoutProgress {
    pub page_count: u32,
    pub page_count_complete: bool,
    pub layout_generation: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeRuntimeInfo {
    pub document_id: NativeRequestId,
    pub revision: u64,
    pub font_generation: u64,
    /// Ready pages only until `page_count_complete` becomes true.
    pub page_count: u32,
    pub page_count_complete: bool,
    /// A change invalidates provisional frames even at the same revision.
    pub layout_generation: u64,
    pub dirty: bool,
    pub editing: bool,
    pub selection: Option<NativeTextSelection>,
    pub composition_id: Option<u64>,
    pub can_undo: bool,
    pub can_redo: bool,
}

impl NativeRuntimeInfo {
    pub fn target(&self) -> NativeRuntimeTarget {
        NativeRuntimeTarget {
            document_id: self.document_id,
            revision: self.revision,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeRuntimeSkipReason {
    SupersededRender,
    StaleFrame,
}

/// Owned bytes/report from one canonical prepare, with allocator slack removed.
/// This token still needs explicit acknowledgement after successful host I/O.
#[derive(Debug)]
pub struct NativeRuntimePreparedSave {
    pub bytes: Box<[u8]>,
    pub content_loss: ContentLossReport,
    pub revision: u64,
    pub token: NativeSaveToken,
    pub caret_policy: NativeSaveCaretPolicy,
    pub caret_saved: bool,
    pub caret_preserved_from_source: bool,
}
impl NativeRuntimePreparedSave {
    fn from_prepared(prepared: PreparedSave) -> Self {
        let caret_policy = prepared.caret_policy();
        let caret_saved = prepared.caret_saved();
        let caret_preserved_from_source = prepared.caret_preserved_from_source();
        let (bytes, content_loss, revision, token) = prepared.into_parts();
        Self {
            bytes: bytes.into_boxed_slice(),
            content_loss,
            revision,
            token,
            caret_policy,
            caret_saved,
            caret_preserved_from_source,
        }
    }
}

pub enum NativeRuntimeOutput {
    Info(NativeRuntimeInfo),
    CommandExecuted(NativeCommandOutcome),
    PictureMoved {
        result: NativeCommandOutcome,
        address: NativePictureObjectAddress,
    },
    SelectionFormatting {
        target: NativeRuntimeTarget,
        font_generation: u64,
        selection: NativeTextSelection,
        formatting: NativeSelectionFormatting,
    },
    ParagraphStyles {
        target: NativeRuntimeTarget,
        selection: NativeTextSelection,
        paragraph_styles: NativeParagraphStyles,
    },
    DocumentQuery {
        target: NativeRuntimeTarget,
        data: String,
    },
    PageBorderFill {
        target: NativeRuntimeTarget,
        border_fill: NativePageBorderFill,
    },
    Watermark {
        target: NativeRuntimeTarget,
        watermark: NativeWatermark,
    },
    PageSetup {
        target: NativeRuntimeTarget,
        page_setup: NativePageSetup,
    },
    TableObject {
        target: NativeRuntimeTarget,
        font_generation: u64,
        page: u32,
        table: NativeTableObject,
    },
    EditableObject {
        target: NativeRuntimeTarget,
        font_generation: u64,
        page: u32,
        object: Option<NativeEditableObject>,
        picture_address: Option<NativePictureObjectAddress>,
        address: Option<NativeObjectAddress>,
    },
    TextShape {
        target: NativeRuntimeTarget,
        values: super::commands::text_shape::NativeTextShape,
        editable: bool,
    },
    TableCellAppearance {
        target: NativeRuntimeTarget,
        appearance: super::commands::NativeTableCellAppearance,
    },
    TableCellSelection {
        target: NativeRuntimeTarget,
        font_generation: u64,
        page: u32,
        selection: Option<NativeTableCellSelection>,
    },
    PictureObject {
        target: NativeRuntimeTarget,
        font_generation: u64,
        page: u32,
        picture: Option<NativePictureObject>,
    },
    SystemFontFamilies {
        target: NativeRuntimeTarget,
        families: Vec<String>,
    },
    ImeContext(NativeImeContext),
    ImeEditContext(Box<NativeImeEditContext>),
    ClipboardFragment {
        target: NativeRuntimeTarget,
        payload: NativeClipboardPayload,
        bytes: Box<[u8]>,
    },
    Clipboard {
        payload: NativeClipboardPayload,
        outcome: Option<NativeEditOutcome>,
    },
    Accessibility {
        target: NativeRuntimeTarget,
        snapshot: NativeAccessibilitySnapshot,
    },
    SearchText {
        target: NativeRuntimeTarget,
        result: NativeSearchResult,
    },
    ReplaceAllMatches {
        target: NativeRuntimeTarget,
        result: NativeReplaceAllResult,
    },
    RenderSnapshot {
        document_id: NativeRequestId,
        snapshot: Arc<NativeRenderSnapshot>,
    },
    DocumentClosed,
    CachesCleared {
        target: NativeRuntimeTarget,
    },
    RasterCacheLimit {
        target: NativeRuntimeTarget,
        max_bytes: usize,
    },
    #[cfg(feature = "native-skia")]
    RasterCacheStats {
        target: NativeRuntimeTarget,
        stats: super::region_cache::NativeRegionCacheStats,
    },
    PageSize {
        target: NativeRuntimeTarget,
        page: u32,
        size: NativePageSize,
    },
    PageSizes {
        target: NativeRuntimeTarget,
        first_page: u32,
        sizes: Box<[NativePageSize]>,
    },
    CaretRect {
        target: NativeRuntimeTarget,
        caret: Option<NativeCaretRect>,
    },
    HitTest {
        target: NativeRuntimeTarget,
        hit: NativeHitTest,
    },
    SelectionRects {
        target: NativeRuntimeTarget,
        rects: Vec<NativeSelectionRect>,
    },
    Edited(NativeEditOutcome),
    PictureOriginal {
        target: NativeRuntimeTarget,
        original: super::picture_object::NativePictureOriginal,
    },
    ExportedDocumentMarkup {
        target: NativeRuntimeTarget,
        format: NativeMarkupFormat,
        bytes: Box<[u8]>,
    },
    ExportedPdf {
        target: NativeRuntimeTarget,
        font_generation: u64,
        first_page: u32,
        page_count: u32,
        bytes: Box<[u8]>,
    },
    Frame {
        document_id: NativeRequestId,
        layout_generation: u64,
        frame: NativeFrame,
    },
    /// Bytes and loss report from a single read-only export. There is no token to settle.
    RecoverySnapshot {
        target: NativeRuntimeTarget,
        format: NativeSaveFormat,
        bytes: Box<[u8]>,
        content_loss: ContentLossReport,
    },
    PreparedSave {
        document_id: NativeRequestId,
        prepared: NativeRuntimePreparedSave,
    },
    SaveStatus {
        document_id: NativeRequestId,
        status: NativeSaveStatus,
    },
    Cancelled,
    Skipped(NativeRuntimeSkipReason),
}

impl fmt::Debug for NativeRuntimeOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Info(_) => "Info",
            Self::CommandExecuted(_) => "CommandExecuted",
            Self::PictureMoved { .. } => "PictureMoved",
            Self::SelectionFormatting { .. } => "SelectionFormatting",
            Self::ParagraphStyles { .. } => "ParagraphStyles",
            Self::PageBorderFill { .. } => "PageBorderFill",
            Self::Watermark { .. } => "Watermark",
            Self::PageSetup { .. } => "PageSetup",
            Self::DocumentQuery { .. } => "DocumentQuery",
            Self::TableObject { .. } => "TableObject",
            Self::TextShape { .. } => "TextShape",
            Self::TableCellAppearance { .. } => "TableCellAppearance",
            Self::TableCellSelection { .. } => "TableCellSelection",
            Self::EditableObject { .. } => "EditableObject",
            Self::PictureObject { .. } => "PictureObject",
            Self::SystemFontFamilies { .. } => "SystemFontFamilies",
            Self::ImeContext(_) => "ImeContext",
            Self::ImeEditContext(_) => "ImeEditContext",
            Self::ClipboardFragment { .. } => "ClipboardFragment",
            Self::Clipboard { .. } => "Clipboard",
            Self::Accessibility { .. } => "Accessibility",
            Self::SearchText { .. } => "SearchText",
            Self::ReplaceAllMatches { .. } => "ReplaceAllMatches",
            Self::RenderSnapshot { .. } => "RenderSnapshot",
            Self::DocumentClosed => "DocumentClosed",
            Self::CachesCleared { .. } => "CachesCleared",
            Self::RasterCacheLimit { .. } => "RasterCacheLimit",
            #[cfg(feature = "native-skia")]
            Self::RasterCacheStats { .. } => "RasterCacheStats",
            Self::PageSize { .. } => "PageSize",
            Self::PageSizes { .. } => "PageSizes",
            Self::CaretRect { .. } => "CaretRect",
            Self::HitTest { .. } => "HitTest",
            Self::SelectionRects { .. } => "SelectionRects",
            Self::Edited(_) => "Edited",
            Self::PictureOriginal { .. } => "PictureOriginal",
            Self::ExportedPdf { .. } => "ExportedPdf",
            Self::ExportedDocumentMarkup { .. } => "ExportedDocumentMarkup",
            Self::Frame { .. } => "Frame",
            Self::RecoverySnapshot { .. } => "RecoverySnapshot",
            Self::PreparedSave { .. } => "PreparedSave",
            Self::SaveStatus { .. } => "SaveStatus",
            Self::Cancelled => "Cancelled",
            Self::Skipped(_) => "Skipped",
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NativeRuntimeFailure {
    pub code: &'static str,
    pub message: String,
    #[cfg(feature = "native-skia")]
    #[serde(skip_serializing_if = "Option::is_none", rename = "pdfDiagnostic")]
    pub pdf_diagnostic: Option<crate::renderer::pdf::DirectPdfFailure>,
}

impl From<NativeHostError> for NativeRuntimeFailure {
    fn from(error: NativeHostError) -> Self {
        let mut message = error.to_string();
        let mut end = message.len().min(4096);
        while !message.is_char_boundary(end) {
            end -= 1;
        }
        message.truncate(end);
        let code = error.code();
        #[cfg(feature = "native-skia")]
        let pdf_diagnostic = match error {
            NativeHostError::DirectPdf(mut failure) => {
                let mut end = failure.message.len().min(4096);
                while !failure.message.is_char_boundary(end) {
                    end -= 1;
                }
                failure.message.truncate(end);
                Some(failure)
            }
            _ => None,
        };
        Self {
            code,
            message,
            #[cfg(feature = "native-skia")]
            pdf_diagnostic,
        }
    }
}

#[derive(Debug)]
pub struct NativeRuntimeCompletion {
    pub request_id: NativeRequestId,
    pub result: Result<NativeRuntimeOutput, NativeRuntimeFailure>,
}

/// Keep completion metadata with its request without growing every queue slot by five timings.
pub type NativeRuntimeTimedCompletion = (NativeRuntimeCompletion, Option<Box<NativeOpenTimings>>);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeRuntimeError {
    InvalidConfig,
    InvalidArgument,
    QueueFull,
    ByteCapacity,
    Closed,
    WorkerFailed,
    RequestIdExhausted,
    WorkerStart(String),
}

impl NativeRuntimeError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidConfig => "invalidConfig",
            Self::InvalidArgument => "invalidArgument",
            Self::QueueFull => "queueFull",
            Self::ByteCapacity => "byteCapacity",
            Self::Closed => "closed",
            Self::WorkerFailed => "workerFailed",
            Self::RequestIdExhausted => "requestIdExhausted",
            Self::WorkerStart(_) => "workerStart",
        }
    }
}
impl fmt::Display for NativeRuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WorkerStart(message) => write!(f, "worker start failed: {message}"),
            _ => f.write_str(self.code()),
        }
    }
}
impl std::error::Error for NativeRuntimeError {}

/// Failed submissions return ownership so a host can retry without losing input.
#[derive(Debug)]
pub struct NativeRuntimeSubmitError {
    pub error: NativeRuntimeError,
    pub command: Box<NativeRuntimeCommand>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeRuntimeCancelOutcome {
    Cancelled,
    TooLate,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stamp {
    target: NativeRuntimeTarget,
    font_generation: u64,
    layout: NativeRuntimeLayoutProgress,
}
struct Shared {
    // An idle owner must still wake on host disconnect.
    mailbox: Weak<SyncSender<WorkerEvent>>,
    lifecycle: AtomicU8,
    latest_render: AtomicU64,
    current: Mutex<Option<Stamp>>,
    budget: Arc<ByteBudget>,
}

struct ByteBudget {
    max_bytes: usize,
    used: AtomicUsize,
}

impl ByteBudget {
    fn try_add(&self, amount: usize) -> bool {
        rhwp_codec_resource::atomic::try_update_usize(
            &self.used,
            Ordering::AcqRel,
            Ordering::Acquire,
            |used| {
                used.checked_add(amount)
                    .filter(|total| *total <= self.max_bytes)
            },
        )
        .is_ok()
    }

    fn reserve(self: &Arc<Self>, bytes: usize) -> Option<Arc<ByteReservation>> {
        self.try_add(bytes).then(|| {
            Arc::new(ByteReservation {
                budget: Arc::clone(self),
                bytes: Mutex::new(Some(bytes)),
            })
        })
    }
}

/// A close/receipt can release a reservation while a worker is preparing its
/// output. The same short lock guards grow and release, so late output cannot
/// recreate a released credit or subtract its bytes twice.
struct ByteReservation {
    budget: Arc<ByteBudget>,
    bytes: Mutex<Option<usize>>,
}

impl ByteReservation {
    fn grow_to(&self, retained: usize) -> bool {
        let mut bytes = self.bytes.lock().unwrap_or_else(|error| error.into_inner());
        let Some(current) = *bytes else {
            return false;
        };
        if retained <= current {
            return true;
        }
        if !self.budget.try_add(retained - current) {
            return false;
        }
        *bytes = Some(retained);
        true
    }

    fn covers(&self, retained: usize) -> bool {
        self.bytes
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .is_some_and(|bytes| retained <= bytes)
    }

    fn release(&self) {
        if let Some(bytes) = self
            .bytes
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .take()
        {
            self.budget.used.fetch_sub(bytes, Ordering::AcqRel);
        }
    }
}

impl Drop for ByteReservation {
    fn drop(&mut self) {
        self.release();
    }
}

/// Weak observation of a runtime's live document stamp. This retains neither
/// the runtime, its queues, nor the document's native objects.
#[derive(Clone)]
pub struct NativeRuntimeObserver {
    shared: Weak<Shared>,
}

impl NativeRuntimeObserver {
    fn current(&self, target: NativeRuntimeTarget) -> Option<Stamp> {
        let shared = self.shared.upgrade()?;
        if shared.lifecycle.load(Ordering::Acquire) != RUNNING {
            return None;
        }
        shared.current(target)
    }

    pub fn is_current(&self, target: NativeRuntimeTarget, font_generation: u64) -> bool {
        self.current(target)
            .is_some_and(|stamp| stamp.font_generation == font_generation)
    }

    /// Read progress without enqueueing work or consuming a completion slot.
    /// Returns None for a replaced, edited or closed document.
    pub fn layout_progress(
        &self,
        target: NativeRuntimeTarget,
    ) -> Option<NativeRuntimeLayoutProgress> {
        self.current(target).map(|stamp| stamp.layout)
    }
}
impl Shared {
    fn current(&self, target: NativeRuntimeTarget) -> Option<Stamp> {
        self.current
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .filter(|stamp| stamp.target == target)
    }
    fn set_current(&self, stamp: Option<Stamp>) {
        *self
            .current
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = stamp;
    }
    fn superseded(&self, id: NativeRequestId) -> bool {
        // `try_send` publishes before the host updates latest_render. A smaller
        // value therefore means this accepted request's publication is pending,
        // not that the worker should skip it. IDs/order are monotonic.
        self.latest_render.load(Ordering::Acquire) > id.0
    }
}
/// A progress sample is advisory. Only a successful completion publishes bytes.
#[derive(Clone)]
pub struct NativeExportProgress {
    value: Arc<AtomicU64>,
    pdf: bool,
}

impl NativeExportProgress {
    /// Completed and total units. A save reports snapshot and serialization.
    pub fn units(&self) -> Option<(u32, u32)> {
        let value = self.value.load(Ordering::Relaxed);
        let total = (value >> 32) as u32;
        (total != 0).then_some((value as u32, total))
    }

    /// A PDF reports completed pages. Saves use steps instead.
    pub fn is_pdf(&self) -> bool {
        self.pdf
    }

    fn report(&self, completed: u32, total: u32) {
        self.value.store(
            (u64::from(total) << 32) | u64::from(completed),
            Ordering::Relaxed,
        );
    }
}

use worker::WorkerEvent;

struct Request {
    progress: Option<NativeExportProgress>,
    id: NativeRequestId,
    command: NativeRuntimeCommand,
    phase: Arc<RequestPhase>,
    reservation: Arc<ByteReservation>,
}
struct InFlight {
    progress: Option<NativeExportProgress>,
    render: bool,
    cancel_after_claim: bool,
    phase: Arc<RequestPhase>,
    reservation: Arc<ByteReservation>,
}

/// A movable host handle; the !Send engine is constructed only inside its worker.
/// Nonblocking polling and submission never wait for queue capacity.
pub struct NativeRuntime {
    config: NativeRuntimeConfig,
    sender: Option<Arc<SyncSender<WorkerEvent>>>,
    completions: Option<Receiver<NativeRuntimeTimedCompletion>>,
    in_flight: HashMap<NativeRequestId, InFlight>,
    shared: Arc<Shared>,
    worker: Option<JoinHandle<()>>,
}

impl NativeRuntime {
    pub fn spawn(config: NativeRuntimeConfig) -> Result<Self, NativeRuntimeError> {
        if !(1..=MAX_OUTSTANDING).contains(&config.max_outstanding)
            || config.max_pending_bytes == 0
            || config.max_pending_bytes > MAX_DOCUMENT_BYTES
        {
            return Err(NativeRuntimeError::InvalidConfig);
        }
        let (sender, requests) = mpsc::sync_channel(config.max_outstanding);
        let sender = Arc::new(sender);
        let (results, completions) = mpsc::sync_channel(config.max_outstanding);
        let shared = Arc::new(Shared {
            mailbox: Arc::downgrade(&sender),
            lifecycle: AtomicU8::new(RUNNING),
            latest_render: AtomicU64::new(0),
            current: Mutex::new(None),
            budget: Arc::new(ByteBudget {
                max_bytes: config.max_pending_bytes,
                used: AtomicUsize::new(0),
            }),
        });
        let worker_shared = Arc::clone(&shared);
        let worker = thread::Builder::new()
            .name("rhwp-native-runtime".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    thread::scope(|scope| worker_loop(requests, results, &worker_shared, scope))
                }));
                worker_shared.set_current(None);
                worker_shared.lifecycle.store(
                    if matches!(result, Ok(true)) {
                        CLOSED
                    } else {
                        FAILED
                    },
                    Ordering::Release,
                );
            })
            .map_err(|error| NativeRuntimeError::WorkerStart(error.to_string()))?;
        Ok(Self {
            config,
            sender: Some(sender),
            completions: Some(completions),
            in_flight: HashMap::new(),
            shared,
            worker: Some(worker),
        })
    }

    pub fn try_submit(
        &mut self,
        command: NativeRuntimeCommand,
    ) -> Result<NativeRequestId, NativeRuntimeSubmitError> {
        let reject = |error, command| NativeRuntimeSubmitError {
            error,
            command: Box::new(command),
        };
        match self.shared.lifecycle.load(Ordering::Acquire) {
            RUNNING => (),
            FAILED => return Err(reject(NativeRuntimeError::WorkerFailed, command)),
            _ => return Err(reject(NativeRuntimeError::Closed, command)),
        }
        if self.in_flight.len() >= self.config.max_outstanding {
            return Err(reject(NativeRuntimeError::QueueFull, command));
        }
        // One immutable export input per owner. Do not let a second prepare
        // publish a newer save token ahead of the pending background save.
        let background = command.is_background();
        if (background || matches!(&command, NativeRuntimeCommand::PrepareSave { .. }))
            && self
                .in_flight
                .values()
                .any(|entry| entry.progress.is_some())
        {
            return Err(reject(NativeRuntimeError::QueueFull, command));
        }
        let reservation = match command.byte_reservation() {
            Ok(reservation) => reservation,
            Err(error) => return Err(reject(error, command)),
        };
        let Some(reservation) = self.shared.budget.reserve(reservation) else {
            return Err(reject(NativeRuntimeError::ByteCapacity, command));
        };
        let Ok(id) = rhwp_codec_resource::atomic::try_update_u64(
            &NEXT_REQUEST_ID,
            Ordering::Relaxed,
            Ordering::Relaxed,
            |value| value.checked_add(1),
        )
        .map(NativeRequestId) else {
            return Err(reject(NativeRuntimeError::RequestIdExhausted, command));
        };
        let phase = Arc::new(RequestPhase::default());
        let render = command.is_render();
        let cancel_after_claim = render
            || background
            || matches!(
                &command,
                NativeRuntimeCommand::Open { .. }
                    | NativeRuntimeCommand::ExportDocumentMarkup { .. }
                    | NativeRuntimeCommand::OpenViewport { .. }
                    | NativeRuntimeCommand::OpenRecovery { .. }
                    | NativeRuntimeCommand::ExportRecoverySnapshot { .. }
            );
        let progress = background.then(|| NativeExportProgress {
            value: Arc::default(),
            pdf: matches!(&command, NativeRuntimeCommand::ExportPdfBackground { .. }),
        });
        let request = Request {
            progress: progress.clone(),
            id,
            command,
            phase: Arc::clone(&phase),
            reservation: Arc::clone(&reservation),
        };
        let Some(sender) = &self.sender else {
            return Err(reject(NativeRuntimeError::Closed, request.command));
        };
        match sender.try_send(WorkerEvent::Command(request)) {
            Ok(()) => {
                self.in_flight.insert(
                    id,
                    InFlight {
                        progress,
                        render,
                        cancel_after_claim,
                        phase,
                        reservation,
                    },
                );
                if render {
                    self.shared.latest_render.store(id.0, Ordering::Release);
                }
                Ok(id)
            }
            Err(TrySendError::Full(WorkerEvent::Command(request))) => {
                Err(reject(NativeRuntimeError::QueueFull, request.command))
            }
            Err(TrySendError::Disconnected(WorkerEvent::Command(request))) => Err(reject(
                if matches!(
                    self.shared.lifecycle.load(Ordering::Acquire),
                    RUNNING | FAILED
                ) {
                    NativeRuntimeError::WorkerFailed
                } else {
                    NativeRuntimeError::Closed
                },
                request.command,
            )),
            Err(_) => unreachable!("try_send returns the submitted command"),
        }
    }

    /// Observe a particular background job without consuming its completion.
    pub fn export_progress(&self, id: NativeRequestId) -> Option<NativeExportProgress> {
        self.in_flight.get(&id)?.progress.clone()
    }

    /// Renders and read-only recovery exports can be cancelled until completion.
    /// Background work accepts cancellation until the owner publishes its result.
    /// An open accepts cancellation until it commits to replacing the owner.
    /// The request and byte reservations remain held until receipt or close.
    /// Other commands can only be cancelled before the worker claims them.
    pub fn cancel(&self, id: NativeRequestId) -> NativeRuntimeCancelOutcome {
        let Some(request) = self.in_flight.get(&id) else {
            return NativeRuntimeCancelOutcome::Unknown;
        };
        if request.phase.cancel(request.cancel_after_claim) {
            NativeRuntimeCancelOutcome::Cancelled
        } else {
            NativeRuntimeCancelOutcome::TooLate
        }
    }

    pub fn try_recv(&mut self) -> Result<Option<NativeRuntimeCompletion>, NativeRuntimeError> {
        self.recv_timeout(Duration::ZERO)
    }

    /// Wait for one completion on the host thread. A zero timeout polls immediately.
    /// Hosts should use a bounded timeout and keep this call off the UI thread.
    pub fn recv_timeout(
        &mut self,
        timeout: Duration,
    ) -> Result<Option<NativeRuntimeCompletion>, NativeRuntimeError> {
        self.recv_timeout_with_open_timings(timeout)
            .map(|receipt| receipt.map(|(completion, _)| completion))
    }

    /// Like [`Self::recv_timeout`], including phase durations for a successful
    /// Open or OpenViewport. Idle layout after publication is not timed here.
    pub fn recv_timeout_with_open_timings(
        &mut self,
        timeout: Duration,
    ) -> Result<Option<NativeRuntimeTimedCompletion>, NativeRuntimeError> {
        let Some(receiver) = &self.completions else {
            return Err(NativeRuntimeError::Closed);
        };
        let result = if timeout.is_zero() {
            receiver.try_recv()
        } else {
            receiver.recv_timeout(timeout).map_err(|error| match error {
                RecvTimeoutError::Timeout => TryRecvError::Empty,
                RecvTimeoutError::Disconnected => TryRecvError::Disconnected,
            })
        };
        match result {
            Ok((mut completion, open_timings)) => {
                if let Some(request) = self.in_flight.remove(&completion.request_id) {
                    request.reservation.release();
                    if request.render
                        && self.shared.superseded(completion.request_id)
                        && !matches!(&completion.result, Ok(NativeRuntimeOutput::Cancelled))
                    {
                        completion.result = Ok(NativeRuntimeOutput::Skipped(
                            NativeRuntimeSkipReason::SupersededRender,
                        ));
                    }
                }
                if let Ok(NativeRuntimeOutput::Frame {
                    document_id,
                    layout_generation,
                    frame,
                }) = &completion.result
                {
                    let reason = if self.shared.superseded(completion.request_id) {
                        Some(NativeRuntimeSkipReason::SupersededRender)
                    } else if self
                        .shared
                        .current(NativeRuntimeTarget {
                            document_id: *document_id,
                            revision: frame.revision,
                        })
                        .is_none_or(|stamp| {
                            stamp.font_generation != frame.font_generation
                                || stamp.layout.layout_generation != *layout_generation
                        })
                    {
                        Some(NativeRuntimeSkipReason::StaleFrame)
                    } else {
                        None
                    };
                    if let Some(reason) = reason {
                        completion.result = Ok(NativeRuntimeOutput::Skipped(reason));
                    }
                }
                if let Ok(NativeRuntimeOutput::RenderSnapshot {
                    document_id,
                    snapshot,
                }) = &completion.result
                {
                    if self
                        .shared
                        .current(NativeRuntimeTarget {
                            document_id: *document_id,
                            revision: snapshot.revision(),
                        })
                        .is_none_or(|stamp| stamp.font_generation != snapshot.font_generation())
                    {
                        completion.result = Ok(NativeRuntimeOutput::Skipped(
                            NativeRuntimeSkipReason::StaleFrame,
                        ));
                    }
                }
                Ok(Some((completion, open_timings)))
            }
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => {
                self.release_reservations();
                Err(
                    if matches!(
                        self.shared.lifecycle.load(Ordering::Acquire),
                        RUNNING | FAILED
                    ) {
                        NativeRuntimeError::WorkerFailed
                    } else {
                        NativeRuntimeError::Closed
                    },
                )
            }
        }
    }

    /// Cancel queued work, stop rendering at its next boundary and discard
    /// unread outputs. Does not persist edits, acknowledge saves, join, or
    /// interrupt an executing native call.
    pub fn close(&mut self) {
        let _ = self.shared.lifecycle.compare_exchange(
            RUNNING,
            CLOSING,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
        self.sender.take();
        self.completions.take();
        self.release_reservations();
    }
    fn release_reservations(&mut self) {
        for request in self.in_flight.values() {
            request.reservation.release();
        }
        self.in_flight.clear();
    }

    pub fn observer(&self) -> NativeRuntimeObserver {
        NativeRuntimeObserver {
            shared: Arc::downgrade(&self.shared),
        }
    }
    pub fn is_finished(&self) -> bool {
        self.worker.as_ref().is_none_or(JoinHandle::is_finished)
    }
    /// Reap only an already-finished thread; never wait for an executing command.
    pub fn try_join(&mut self) -> Result<bool, NativeRuntimeError> {
        if !self.is_finished() {
            return Ok(false);
        }
        if let Some(worker) = self.worker.take() {
            if worker.join().is_err() {
                return Err(NativeRuntimeError::WorkerFailed);
            }
        }
        if matches!(
            self.shared.lifecycle.load(Ordering::Acquire),
            RUNNING | FAILED
        ) {
            Err(NativeRuntimeError::WorkerFailed)
        } else {
            Ok(true)
        }
    }
}
impl Drop for NativeRuntime {
    fn drop(&mut self) {
        self.close();
    }
}
