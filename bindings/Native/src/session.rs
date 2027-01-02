//! 길이가 명시된 요청과 스레드 소유 handle을 사용하는 native host ABI.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;
use std::os::raw::c_char;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use rhwp_core::document_core::native_interaction::{
    NativeTextPosition, NativeTextSelection, NativeVerticalDirection,
};
use rhwp_core::native_host::accessibility::NativeAccessibilityRequest;
use rhwp_core::native_host::clipboard::{MAX_FRAGMENT_BYTES, MAX_HTML_OBJECT_BYTES};
use rhwp_core::native_host::commands::{
    NativeEditCommand, MAX_CREATE_TABLE_CELLS, MAX_CREATE_TABLE_COLUMNS, MAX_CREATE_TABLE_ROWS,
    MAX_EQUATION_FONT_SIZE, MAX_EQUATION_SCRIPT_BYTES, MAX_SHAPE_SIZE, MIN_EQUATION_FONT_SIZE,
    MIN_SHAPE_SIZE,
};
use rhwp_core::native_host::editor::ime_edit::{NativeImeEdit, NativeImeEditContext};
use rhwp_core::native_host::editor::{NativeCompositionFocusLoss, NativeEditOutcome, NativeEditor};
use rhwp_core::native_host::form_control::form_edit_selection;
use rhwp_core::native_host::picture_object::{
    NativePictureObjectAddress, NativePictureOriginal, MAX_PICTURE_BYTES, MAX_PICTURE_SIZE,
};
use rhwp_core::native_host::presentation::{NativePresentationId, NativePresentationStamp};
use rhwp_core::native_host::runtime::{
    NativeRequestId, NativeRuntime, NativeRuntimeCommand, NativeRuntimeConfig, NativeRuntimeOutput,
    NativeRuntimeTarget,
};
use rhwp_core::native_host::save::{
    NativeSaveFormat, NativeSaveStatus, NativeSaveToken, PreparedSave,
};
use rhwp_core::native_host::search::{NativeSearchRequest, MAX_REPLACE_ALL_MATCHES};
use rhwp_core::native_host::table_cell_selection::{
    NativeCellGridRange, NativeTableCellMove, NativeTableCellPoint, NativeTableCellQuery,
};
use rhwp_core::native_host::view::{
    NativePagePoint, NativeView, NativeViewConfig, NativeViewPoint, NativeViewRect, NativeViewState,
};
use rhwp_core::native_host::{
    NativeDocumentSession, NativeHostError, NativePdfImportLayout, MAX_DOCUMENT_BYTES,
};
use serde::Deserialize;
use serde_json::{json, Value};

const MAX_SESSIONS: usize = 8;
const MAX_REQUEST_BYTES: usize = 1024 * 1024;
const MAX_BUFFER_BYTES: usize = 128 * 1024 * 1024;
const MAX_BUFFERS: usize = 64;
const MAX_WORKER_POLL_WAIT_MS: u64 = 10;
static NEXT_HANDLE: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
struct Host {
    sessions: HashMap<u64, ManagedSession>,
    workers: HashMap<u64, NativeRuntime>,
    presentation_sources: HashMap<u64, NativePresentationId>,
    buffers: HashMap<u64, Vec<u8>>,
    buffer_bytes: usize,
}

impl Host {
    fn close_presentation_sources(&mut self) {
        for (_, source) in self.presentation_sources.drain() {
            let _ = crate::presentation::registry().close_source(source);
        }
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        // Global source handles must not outlive a disappearing TLS owner.
        // Already transferred snapshots/leases retain their independent data.
        self.close_presentation_sources();
    }
}

enum ManagedSession {
    View(Box<NativeDocumentSession>),
    Edit(Box<NativeEditor>),
}

impl ManagedSession {
    fn session(&self) -> &NativeDocumentSession {
        match self {
            Self::View(session) => session,
            Self::Edit(editor) => editor.session(),
        }
    }
    fn editor_mut(&mut self) -> Result<&mut NativeEditor, NativeHostError> {
        match self {
            Self::Edit(editor) => Ok(editor),
            Self::View(_) => Err(NativeHostError::InvalidArgument(
                "beginEdit is required".into(),
            )),
        }
    }
    fn set_fonts(
        &mut self,
        paths: &[std::path::PathBuf],
        environment: Option<rhwp_core::renderer::font_environment::FontEnvironment>,
    ) -> Result<bool, NativeHostError> {
        match self {
            Self::View(session) => session.set_font_sources(paths, environment),
            Self::Edit(editor) => {
                editor.set_font_sources(editor.session().revision(), paths, environment)
            }
        }
    }
    fn prepare_save(&mut self, format: NativeSaveFormat) -> Result<PreparedSave, NativeHostError> {
        match self {
            Self::View(session) => session.prepare_save(format),
            Self::Edit(editor) => editor.prepare_save(format),
        }
    }
    fn acknowledge_save(
        &mut self,
        token: NativeSaveToken,
    ) -> Result<NativeSaveStatus, NativeHostError> {
        match self {
            Self::View(session) => session.acknowledge_save(token),
            Self::Edit(editor) => editor.acknowledge_save(token),
        }
    }
    fn cancel_save(&mut self, token: NativeSaveToken) -> Result<NativeSaveStatus, NativeHostError> {
        match self {
            Self::View(session) => session.cancel_save(token),
            Self::Edit(editor) => editor.cancel_save(token),
        }
    }
    fn editing_info(&self) -> (bool, bool, Option<u64>) {
        match self {
            Self::View(_) => (false, false, None),
            Self::Edit(editor) => (
                editor.can_undo(),
                editor.can_redo(),
                editor.composition_id(),
            ),
        }
    }
}

fn edit_result(outcome: NativeEditOutcome) -> Value {
    json!({"ok":true,"outcome":outcome})
}

impl Host {
    fn begin_edit(
        &mut self,
        handle: u64,
        expected_revision: u64,
        selection: NativeTextSelection,
    ) -> Result<Value, NativeHostError> {
        self.sessions
            .get(&handle)
            .ok_or_else(invalid_handle)?
            .session()
            .check_revision(expected_revision)?;
        let record = self.sessions.remove(&handle).ok_or_else(invalid_handle)?;
        match record {
            ManagedSession::View(session) => match NativeEditor::try_new(*session, selection) {
                Ok(editor) => {
                    let result = edit_result(NativeEditOutcome {
                        revision: editor.session().revision(),
                        selection: editor.selection().clone(),
                        document_changed: false,
                        history_changed: false,
                        composition_id: None,
                    });
                    self.sessions
                        .insert(handle, ManagedSession::Edit(Box::new(editor)));
                    Ok(result)
                }
                Err(failed) => {
                    let (session, error) = *failed;
                    self.sessions
                        .insert(handle, ManagedSession::View(Box::new(session)));
                    Err(error)
                }
            },
            ManagedSession::Edit(mut editor) => {
                let result = editor
                    .set_selection(expected_revision, selection)
                    .map(edit_result);
                self.sessions.insert(handle, ManagedSession::Edit(editor));
                result
            }
        }
    }
}

thread_local! {
    static HOST: RefCell<Host> = RefCell::new(Host::default());
}

#[derive(Deserialize)]
#[serde(
    tag = "op",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Request {
    ExportPictureOriginal {
        expected_revision: u64,
        address: NativePictureObjectAddress,
        max_output_bytes: Option<usize>,
    },
    ExecuteCommand {
        command: rhwp_core::native_host::commands::NativeEditCommand,
        expected_revision: u64,
    },
    SelectionFormatting {
        expected_revision: u64,
        font_generation: u64,
        selection: NativeTextSelection,
    },
    ParagraphStyles {
        expected_revision: u64,
        selection: NativeTextSelection,
    },
    PageBorderFill {
        expected_revision: u64,
        page: u32,
    },
    Watermark {
        expected_revision: u64,
        page: u32,
    },
    PageSetup {
        expected_revision: u64,
        page: Option<u32>,
        section: Option<u32>,
    },
    TableObject {
        expected_revision: u64,
        position: NativeTextPosition,
        page: u32,
    },
    TextShape {
        expected_revision: u64,
        selection: NativeTextSelection,
        #[serde(default)]
        cell_block: bool,
        #[serde(default)]
        cells: Vec<u32>,
    },
    TableCellAppearance {
        expected_revision: u64,
        selection: NativeTextSelection,
        #[serde(default)]
        all: bool,
        #[serde(default)]
        cells: Vec<u32>,
    },
    TableCellSelection {
        expected_revision: u64,
        font_generation: u64,
        page: u32,
        anchor: Option<NativeTextPosition>,
        focus: Option<NativeTextPosition>,
        point: Option<NativeTableCellPoint>,
        grid_range: Option<NativeCellGridRange>,
        #[serde(default)]
        summary_only: bool,
        outer_border_tolerance: Option<f64>,
        movement: Option<NativeTableCellMove>,
        #[serde(default)]
        extend: bool,
        #[serde(default)]
        all: bool,
        #[serde(default)]
        cells: Vec<u32>,
    },
    SystemFontFamilies {
        expected_revision: u64,
    },
    ReplaceAllMatches {
        expected_revision: u64,
        request: NativeSearchRequest,
        text: String,
    },
    ImeContext {
        expected_revision: u64,
    },
    ImeEditContext {
        expected_revision: u64,
    },
    ApplyImeEdit {
        expected_revision: u64,
        expected: Box<NativeImeEditContext>,
        edit: NativeImeEdit,
    },
    CopySelection {
        expected_revision: u64,
    },
    CutSelection {
        expected_revision: u64,
    },
    PasteText {
        text: String,
        expected_revision: u64,
    },
    PasteHtml {
        html: String,
        expected_revision: u64,
    },
    Info {},
    /// Omitted/null selection uses the current editor selection (none for a
    /// viewer). An explicit selection affects only this read-only snapshot.
    Accessibility {
        request: NativeAccessibilityRequest,
        selection: Option<NativeTextSelection>,
    },
    PrepareSave {
        format: NativeSaveFormat,
    },
    AcknowledgeSave {
        token: NativeSaveToken,
    },
    CancelSave {
        token: NativeSaveToken,
    },
    BeginEdit {
        selection: NativeTextSelection,
        expected_revision: u64,
    },
    SetSelection {
        selection: NativeTextSelection,
        expected_revision: u64,
    },
    ReplaceSelection {
        text: String,
        expected_revision: u64,
    },
    BeginComposition {
        expected_revision: u64,
    },
    UpdateComposition {
        composition_id: u64,
        text: String,
        expected_revision: u64,
    },
    CommitComposition {
        composition_id: u64,
        expected_revision: u64,
    },
    CancelComposition {
        composition_id: u64,
        expected_revision: u64,
    },
    FocusLost {
        policy: NativeCompositionFocusLoss,
        expected_revision: u64,
    },
    Undo {
        expected_revision: u64,
    },
    Redo {
        expected_revision: u64,
    },
    ClearHistory {
        expected_revision: u64,
    },
    HitTest {
        page: u32,
        x: f64,
        y: f64,
    },
    Caret {
        position: NativeTextPosition,
    },
    SelectionRects {
        selection: NativeTextSelection,
    },
    MoveVertical {
        position: NativeTextPosition,
        direction: NativeVerticalDirection,
        preferred_x: Option<f64>,
    },
    FontState {},
    SetFonts {
        paths: Vec<std::path::PathBuf>,
        environment: Option<rhwp_core::renderer::font_environment::FontEnvironment>,
    },
    IsFrameCurrent {
        revision: u64,
        font_generation: u64,
    },
    ClearCaches {},
    CacheStats {},
    SetRasterCacheLimit {
        max_bytes: usize,
    },
    RasterCacheStats {},
    PageSize {
        page: u32,
    },
    PageSizes {
        first_page: u32,
        page_count: u32,
    },
    Render {
        page: u32,
        scale: f64,
    },
    RenderRegion {
        page: u32,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        scale: f64,
    },
    RenderPatch {
        page: u32,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        scale: f64,
    },
    RenderTiledRegion {
        page: u32,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        scale: f64,
    },
}

#[derive(Deserialize)]
#[serde(
    tag = "op",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum HostRequest {
    WorkerCreate {
        #[serde(default)]
        config: NativeRuntimeConfig,
    },
    WorkerSubmit {
        worker: u64,
        command: NativeRuntimeCommand,
    },
    WorkerOpen {
        worker: u64,
        replace: Option<NativeRuntimeTarget>,
        password: Option<Vec<u8>>,
        pdf_layout: Option<NativePdfImportLayout>,
    },
    WorkerOpenViewport {
        worker: u64,
        replace: Option<NativeRuntimeTarget>,
        password: Option<Vec<u8>>,
    },
    WorkerOpenRecovery {
        worker: u64,
        replace: Option<NativeRuntimeTarget>,
    },
    /// The data span holds UTF-8 HTML whose pictures are `data:` URLs.
    WorkerPasteHtml {
        worker: u64,
        target: NativeRuntimeTarget,
    },
    WorkerPasteFragment {
        worker: u64,
        target: NativeRuntimeTarget,
    },
    WorkerInsertPicture {
        worker: u64,
        target: NativeRuntimeTarget,
    },
    WorkerPoll {
        worker: u64,
        progress_request_id: Option<NativeRequestId>,
        wait_ms: Option<u64>,
    },
    WorkerCancel {
        worker: u64,
        request_id: NativeRequestId,
    },
    WorkerClose {
        worker: u64,
    },
    WorkerStatus {
        worker: u64,
    },
    WorkerRelease {
        worker: u64,
    },
    PresentationConfigure {
        worker: u64,
        stamp: NativePresentationStamp,
    },
    View {
        state: NativeViewState,
        command: ViewCommand,
    },
}

#[derive(Deserialize)]
#[serde(
    tag = "action",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum ViewCommand {
    State {},
    Configure {
        config: NativeViewConfig,
    },
    Scroll {
        x: f64,
        y: f64,
    },
    ScrollBy {
        x: f64,
        y: f64,
    },
    ZoomAt {
        zoom: f64,
        x: f64,
        y: f64,
    },
    PageAt {
        x: f64,
        y: f64,
    },
    PointInViewport {
        page: u32,
        x: f64,
        y: f64,
    },
    EnsureCaret {
        page: u32,
        rect: NativeViewRect,
        margin: f64,
    },
}

/// Platform-neutral host operations. Worker open and picture insertion consume binary bytes.
/// With `workerOpenViewport`, the first Info can describe a page prefix. Query
/// `info` on the same worker until `pageCountComplete` before using the total.
/// # Safety
/// Each nonempty span must be readable for its declared length during the call.
#[no_mangle]
pub unsafe extern "C" fn rhwp_native_host_request(
    request: *const u8,
    request_len: usize,
    data: *const u8,
    data_len: usize,
) -> *mut c_char {
    response(|| {
        let request = unsafe { input(request, request_len, MAX_REQUEST_BYTES)? };
        let request: HostRequest = serde_json::from_slice(request)
            .map_err(|_| NativeHostError::InvalidArgument("invalid host request JSON".into()))?;
        let byte_limit = match &request {
            HostRequest::WorkerOpen { .. }
            | HostRequest::WorkerOpenViewport { .. }
            | HostRequest::WorkerOpenRecovery { .. } => MAX_DOCUMENT_BYTES,
            HostRequest::WorkerInsertPicture { .. } => MAX_PICTURE_BYTES,
            HostRequest::WorkerPasteHtml { .. } => MAX_HTML_OBJECT_BYTES,
            HostRequest::WorkerPasteFragment { .. } => MAX_FRAGMENT_BYTES,
            _ if data_len != 0 => {
                return Err(NativeHostError::InvalidArgument(
                    "this request does not accept binary data".into(),
                ))
            }
            _ => 0,
        };
        let data = unsafe { input(data, data_len, byte_limit)? };
        match request {
            HostRequest::WorkerCreate { config } => HOST.with(|host| {
                let mut host = host.borrow_mut();
                if host.workers.len() >= 4 { return Err(NativeHostError::LimitExceeded("release finished workers before creating more (max 4)".into())); }
                let worker = next_handle()?;
                let runtime = match NativeRuntime::spawn(config) { Ok(runtime) => runtime, Err(error) => return Ok(json!({"ok":false,"code":error.code(),"error":error.to_string()})) };
                host.workers.insert(worker,runtime);
                Ok(json!({"ok":true,"worker":worker}))
            }),
            HostRequest::WorkerSubmit { worker, command } => HOST.with(|host| {
                let mut host=host.borrow_mut();
                let runtime=host.workers.get_mut(&worker).ok_or_else(invalid_handle)?;
                Ok(worker_submit_result(runtime.try_submit(command)))
            }),
            HostRequest::WorkerOpen { worker,replace,password,pdf_layout } => HOST.with(|host| {
                let mut host=host.borrow_mut();
                let runtime=host.workers.get_mut(&worker).ok_or_else(invalid_handle)?;
                Ok(worker_submit_result(runtime.try_submit(NativeRuntimeCommand::Open {replace,bytes:data.to_vec(),password,pdf_layout})))
            }),
            HostRequest::WorkerOpenViewport { worker, replace, password } => HOST.with(|host| {
                let mut host = host.borrow_mut();
                let runtime = host.workers.get_mut(&worker).ok_or_else(invalid_handle)?;
                Ok(worker_submit_result(runtime.try_submit(NativeRuntimeCommand::OpenViewport {
                    replace,
                    bytes: data.to_vec(),
                    password,
                })))
            }),
            HostRequest::WorkerOpenRecovery { worker,replace } => HOST.with(|host| {
                let mut host=host.borrow_mut();
                let runtime=host.workers.get_mut(&worker).ok_or_else(invalid_handle)?;
                Ok(worker_submit_result(runtime.try_submit(NativeRuntimeCommand::OpenRecovery {replace,bytes:data.to_vec()})))
            }),
            HostRequest::WorkerPasteHtml { worker, target } => {
                let html = std::str::from_utf8(data)
                    .map_err(|_| NativeHostError::InvalidArgument("clipboard HTML must be UTF-8".into()))?
                    .to_owned();
                HOST.with(|host| {
                    let mut host = host.borrow_mut();
                    let runtime = host.workers.get_mut(&worker).ok_or_else(invalid_handle)?;
                    Ok(worker_submit_result(runtime.try_submit(NativeRuntimeCommand::PasteHtmlObjects { target, html })))
                })
            },
            HostRequest::WorkerPasteFragment { worker, target } => HOST.with(|host| {
                let mut host = host.borrow_mut();
                let runtime = host.workers.get_mut(&worker).ok_or_else(invalid_handle)?;
                Ok(worker_submit_result(runtime.try_submit(NativeRuntimeCommand::PasteFragment { target, bytes: data.to_vec() })))
            }),
            HostRequest::WorkerInsertPicture { worker, target } => HOST.with(|host| {
                let mut host = host.borrow_mut();
                let runtime = host.workers.get_mut(&worker).ok_or_else(invalid_handle)?;
                Ok(worker_submit_result(runtime.try_submit(NativeRuntimeCommand::InsertPicture {
                    target,
                    bytes: data.to_vec(),
                })))
            }),
            HostRequest::WorkerPoll { worker, wait_ms, progress_request_id } => HOST.with(|host| {
                let mut host=host.borrow_mut();
                let runtime=host.workers.get_mut(&worker).ok_or_else(invalid_handle)?;
                // Receipt releases the in-flight entry. Hold one observer across the poll.
                let observer = progress_request_id.and_then(|id| runtime.export_progress(id));
                let wait = Duration::from_millis(wait_ms.unwrap_or(0).min(MAX_WORKER_POLL_WAIT_MS));
                let mut failed = false;
                let completion = match runtime.recv_timeout_with_open_timings(wait) {
                    Ok(None) => Value::Null,
                    Ok(Some((completion, open_timings))) => {
                        let mut output=match completion.result {
                            Ok(output) => worker_output(&mut host,worker,output),
                            Err(error) => {
                                let response = json!({"ok":false,"code":error.code,"error":error.message});
                                #[cfg(feature = "native-skia")]
                                let response = if let Some(diagnostic) = error.pdf_diagnostic {
                                    let mut response = response;
                                    response["pdfDiagnostic"] = json!(diagnostic);
                                    response
                                } else {
                                    response
                                };
                                response
                            },
                        };
                        failed = progress_request_id == Some(completion.request_id)
                            && !matches!(output.get("kind").and_then(Value::as_str), Some("preparedSave" | "exportedPdf"));
                        output["requestId"]=json!(completion.request_id);
                        if let Some(timings) = open_timings {
                            output["openTimingsUs"] = json!(timings);
                        }
                        output
                    }
                    Err(error) => return Ok(json!({"ok":false,"code":error.code(),"error":error.to_string()})),
                };
                let mut envelope = json!({"ok":true,"completion":completion});
                if let Some(id) = progress_request_id {
                    envelope["progress"] = observer.filter(|_| !failed).and_then(|observer| {
                        let (completed,total) = observer.units()?;
                        Some(if observer.is_pdf() {
                            json!({"requestId":id,"completedPages":completed,"totalPages":total})
                        } else {
                            json!({"requestId":id,"completedSteps":completed,"totalSteps":total})
                        })
                    }).unwrap_or(Value::Null);
                }
                Ok(envelope)
            }),
            HostRequest::WorkerCancel { worker,request_id } => HOST.with(|host| {
                let host=host.borrow();
                let runtime=host.workers.get(&worker).ok_or_else(invalid_handle)?;
                Ok(json!({"ok":true,"outcome":runtime.cancel(request_id)}))
            }),
            HostRequest::WorkerClose { worker } => HOST.with(|host| {
                let mut host=host.borrow_mut();
                let runtime=host.workers.get_mut(&worker).ok_or_else(invalid_handle)?;
                runtime.close();
                let finished = runtime.is_finished();
                if let Some(source) = host.presentation_sources.remove(&worker) {
                    let _ = crate::presentation::registry().close_source(source);
                }
                Ok(json!({"ok":true,"isFinished":finished}))
            }),
            HostRequest::WorkerStatus { worker } => HOST.with(|host| {
                let host=host.borrow();
                let runtime=host.workers.get(&worker).ok_or_else(invalid_handle)?;
                Ok(json!({"ok":true,"isFinished":runtime.is_finished()}))
            }),
            HostRequest::WorkerRelease { worker } => HOST.with(|host| {
                let mut host=host.borrow_mut();
                if !host.workers.get(&worker).ok_or_else(invalid_handle)?.is_finished() {return Err(NativeHostError::InvalidArgument("close worker and wait for isFinished before releasing it or unloading the library".into()));}
                let mut runtime=host.workers.remove(&worker).ok_or_else(invalid_handle)?;
                if let Some(source) = host.presentation_sources.remove(&worker) {
                    let _ = crate::presentation::registry().close_source(source);
                }
                match runtime.try_join() {
                    Ok(true)=>Ok(json!({"ok":true})),
                    Ok(false)=>unreachable!("finished worker can join"),
                    Err(error)=>Ok(json!({"ok":false,"code":error.code(),"error":error.to_string()})),
                }
            }),
            HostRequest::PresentationConfigure { worker, stamp } => HOST.with(|host| {
                let mut host = host.borrow_mut();
                let runtime = host.workers.get(&worker).ok_or_else(invalid_handle)?;
                let registry = crate::presentation::registry();
                let source = if let Some(source) = host.presentation_sources.get(&worker).copied() {
                    registry.configure_source(source, stamp)?;
                    source
                } else {
                    let source = registry.create_source(runtime.observer(), stamp)?;
                    host.presentation_sources.insert(worker, source);
                    source
                };
                Ok(json!({"ok":true,"source":source,"stamp":stamp}))
            }),
            HostRequest::View { state, command } => {
                let mut view = NativeView::try_from(state)?;
                let mut query = Value::Null;
                match command {
                    ViewCommand::State {} => {}
                    ViewCommand::Configure { config } => {
                        view.set_config(config)?;
                    }
                    ViewCommand::Scroll { x, y } => {
                        view.set_scroll(NativeViewPoint { x, y })?;
                    }
                    ViewCommand::ScrollBy { x, y } => {
                        view.scroll_by(NativeViewPoint { x, y })?;
                    }
                    ViewCommand::ZoomAt { zoom, x, y } => {
                        view.zoom_at(zoom, NativeViewPoint { x, y })?;
                    }
                    ViewCommand::PageAt { x, y } => {
                        query = json!(view.viewport_to_page(NativeViewPoint { x, y })?);
                    }
                    ViewCommand::PointInViewport { page, x, y } => {
                        query = json!(view.page_to_viewport(NativePagePoint {
                            page,
                            point: NativeViewPoint { x, y }
                        })?);
                    }
                    ViewCommand::EnsureCaret { page, rect, margin } => {
                        view.ensure_caret_visible(page, rect, margin)?;
                    }
                }
                Ok(
                    json!({"ok":true,"state":view.state(),"contentSize":view.content_size(),"scrollLimit":view.scroll_limit(),"visible":view.visible_regions(),"rasterScale":view.raster_scale(),"query":query}),
                )
            }
        }
    })
}

fn worker_submit_result(
    result: Result<NativeRequestId, rhwp_core::native_host::runtime::NativeRuntimeSubmitError>,
) -> Value {
    match result {
        Ok(id) => json!({"ok":true,"requestId":id}),
        Err(error) => json!({"ok":false,"code":error.error.code(),"error":error.error.to_string()}),
    }
}

fn worker_output(host: &mut Host, worker: u64, output: NativeRuntimeOutput) -> Value {
    let cancel = match &output {
        NativeRuntimeOutput::PreparedSave {
            document_id,
            prepared,
        } => Some((*document_id, prepared.token)),
        _ => None,
    };
    let result: Result<Value, NativeHostError> = (|| {
        Ok(match output {
            NativeRuntimeOutput::CommandExecuted(result) => {
                json!({"ok":true,"kind":"command","outcome":result.outcome,"preferredX":result.preferred_x,"object":result.object})
            }
            NativeRuntimeOutput::PictureMoved { result, address } => {
                json!({"ok":true,"kind":"command","outcome":result.outcome,"preferredX":result.preferred_x,"movedPicture":address})
            }
            NativeRuntimeOutput::SelectionFormatting {
                target,
                font_generation,
                selection,
                formatting,
            } => {
                json!({"ok":true,"kind":"selectionFormatting","target":target,
                    "fontGeneration":font_generation,"selection":selection,"formatting":formatting})
            }
            NativeRuntimeOutput::ParagraphStyles {
                target,
                selection,
                paragraph_styles,
            } => {
                json!({"ok":true,"kind":"paragraphStyles","target":target,"selection":selection,
                    "currentStyleId":paragraph_styles.current_style_id,"styles":paragraph_styles.styles})
            }
            NativeRuntimeOutput::PageBorderFill {
                target,
                border_fill,
            } => {
                json!({"ok":true,"kind":"pageBorderFill","target":target,"borderFill":border_fill})
            }
            NativeRuntimeOutput::Watermark { target, watermark } => {
                json!({"ok":true,"kind":"watermark","target":target,"watermark":watermark})
            }
            NativeRuntimeOutput::PageSetup { target, page_setup } => {
                json!({"ok":true,"kind":"pageSetup","target":target,"pageSetup":page_setup})
            }
            NativeRuntimeOutput::DocumentQuery { target, data } => {
                json!({"ok":true,"kind":"documentQuery","target":target,"data":serde_json::from_str::<Value>(&data).map_err(|e| NativeHostError::InvalidArgument(e.to_string()))?})
            }
            NativeRuntimeOutput::TableObject {
                target,
                font_generation,
                page,
                table,
            } => {
                json!({"ok":true,"kind":"tableObject","target":target,
                    "fontGeneration":font_generation,"page":page,"table":table})
            }
            NativeRuntimeOutput::EditableObject {
                target,
                font_generation,
                page,
                object,
                picture_address,
                address,
            } => {
                json!({"ok":true,"kind":"editableObject","target":target,"fontGeneration":font_generation,"page":page,"object":object,"pictureAddress":picture_address,"address":address})
            }
            NativeRuntimeOutput::PictureOriginal { target, original } => {
                let mut value = picture_original_result(host, original)?;
                value["target"] = json!(target);
                value
            }
            NativeRuntimeOutput::TextShape {
                target,
                values,
                editable,
            } => {
                json!({"ok":true,"kind":"textShape","target":target,"values":values,"editable":editable})
            }
            NativeRuntimeOutput::TableCellAppearance { target, appearance } => {
                json!({"ok":true,"kind":"tableCellAppearance","target":target,"appearance":appearance})
            }
            NativeRuntimeOutput::TableCellSelection {
                target,
                font_generation,
                page,
                selection,
            } => {
                json!({"ok":true,"kind":"tableCellSelection","target":target,
                    "fontGeneration":font_generation,"page":page,"selection":selection})
            }
            NativeRuntimeOutput::PictureObject {
                target,
                font_generation,
                page,
                picture,
            } => {
                json!({"ok":true,"kind":"pictureObject","target":target,
                    "fontGeneration":font_generation,"page":page,"picture":picture})
            }
            NativeRuntimeOutput::SystemFontFamilies { target, families } => {
                json!({"ok":true,"kind":"systemFontFamilies","target":target,"families":families})
            }
            NativeRuntimeOutput::ImeContext(context) => {
                json!({"ok":true,"kind":"imeContext","context":context})
            }
            NativeRuntimeOutput::ImeEditContext(context) => {
                json!({"ok":true,"kind":"imeEditContext","context":context})
            }
            NativeRuntimeOutput::ClipboardFragment {
                target,
                payload,
                bytes,
            } => {
                let byte_length = bytes.len();
                let buffer = retain_buffer(host, bytes.into_vec())?;
                json!({"ok":true,"kind":"clipboardFragment","target":target,"payload":payload,"buffer":buffer,"byteLength":byte_length})
            }
            NativeRuntimeOutput::Clipboard { payload, outcome } => {
                json!({"ok":true,"kind":"clipboard","payload":payload,"outcome":outcome})
            }
            NativeRuntimeOutput::SearchText { target, result } => {
                json!({"ok":true,"kind":"searchText","target":target,"result":result})
            }
            NativeRuntimeOutput::ReplaceAllMatches { target, result } => {
                json!({"ok":true,"kind":"replaceAllMatches","target":target,"result":result})
            }
            NativeRuntimeOutput::Accessibility { target, snapshot } => {
                json!({"ok":true,"kind":"accessibility","target":target,"snapshot":snapshot})
            }
            NativeRuntimeOutput::RenderSnapshot {
                document_id,
                snapshot,
            } => {
                let source = host
                    .presentation_sources
                    .get(&worker)
                    .copied()
                    .ok_or_else(|| {
                        NativeHostError::InvalidArgument(
                            "configure the worker presentation source before exporting a snapshot"
                                .into(),
                        )
                    })?;
                let registry = crate::presentation::registry();
                let handle = registry.retain_snapshot(source, document_id.as_u64(), snapshot)?;
                let info = match registry.snapshot_info(handle) {
                    Ok(info) => info,
                    Err(error) => {
                        let _ = registry.release_snapshot(handle);
                        return Err(error);
                    }
                };
                json!({"ok":true,"kind":"renderSnapshot","snapshot":handle,"documentId":document_id,"info":info})
            }
            NativeRuntimeOutput::Info(info) => {
                let mut encoded = json!(info);
                if let Some(fields) = encoded.as_object_mut() {
                    if let Some(dirty) = fields.remove("dirty") {
                        fields.insert("isDirty".into(), dirty);
                    }
                }
                json!({"ok":true,"kind":"info","info":encoded})
            }
            NativeRuntimeOutput::DocumentClosed => json!({"ok":true,"kind":"documentClosed"}),
            NativeRuntimeOutput::CachesCleared { target } => {
                json!({"ok":true,"kind":"cachesCleared","target":target})
            }
            NativeRuntimeOutput::RasterCacheLimit { target, max_bytes } => {
                json!({"ok":true,"kind":"rasterCacheLimit","target":target,"maxBytes":max_bytes})
            }
            #[cfg(feature = "native-skia")]
            NativeRuntimeOutput::RasterCacheStats { target, stats } => {
                json!({"ok":true,"kind":"rasterCacheStats","target":target,"stats":stats})
            }
            NativeRuntimeOutput::PageSize { target, page, size } => {
                json!({"ok":true,"kind":"pageSize","target":target,"page":page,"size":size})
            }
            NativeRuntimeOutput::PageSizes {
                target,
                first_page,
                sizes,
            } => {
                json!({"ok":true,"kind":"pageSizes","target":target,"firstPage":first_page,"sizes":sizes})
            }
            NativeRuntimeOutput::CaretRect { target, caret } => {
                json!({"ok":true,"kind":"caret","target":target,"caret":caret})
            }
            NativeRuntimeOutput::HitTest { target, hit } => {
                json!({"ok":true,"kind":"hit","target":target,"hit":hit})
            }
            NativeRuntimeOutput::SelectionRects { target, rects } => {
                json!({"ok":true,"kind":"selectionRects","target":target,"rects":rects})
            }
            NativeRuntimeOutput::Edited(outcome) => {
                json!({"ok":true,"kind":"edited","outcome":outcome})
            }
            NativeRuntimeOutput::ExportedDocumentMarkup {
                target,
                format,
                bytes,
            } => {
                let byte_length = bytes.len();
                let buffer = retain_buffer(host, bytes.into_vec())?;
                json!({"ok":true,"kind":"documentMarkup","buffer":buffer,"byteLength":byte_length,
                "target":target,"format":format})
            }
            NativeRuntimeOutput::ExportedPdf {
                target,
                font_generation,
                first_page,
                page_count,
                bytes,
            } => {
                let byte_length = bytes.len();
                let buffer = retain_buffer(host, bytes.into_vec())?;
                json!({"ok":true,"kind":"exportedPdf","buffer":buffer,"byteLength":byte_length,
                "target":target,"fontGeneration":font_generation,"firstPage":first_page,"pageCount":page_count})
            }
            NativeRuntimeOutput::Frame {
                document_id,
                frame,
                layout_generation,
            } => {
                let mut value = frame_result(host, frame)?;
                value["kind"] = json!("frame");
                value["documentId"] = json!(document_id);
                value["layoutGeneration"] = json!(layout_generation);
                value
            }
            NativeRuntimeOutput::RecoverySnapshot {
                target,
                format,
                bytes,
                content_loss,
            } => {
                let byte_length = bytes.len();
                let report: Value =
                    serde_json::from_str(&content_loss.to_json()).expect("valid content-loss JSON");
                let buffer = retain_buffer(host, bytes.into_vec())?;
                json!({"ok":true,"kind":"recoverySnapshot","target":target,"format":format,
                    "buffer":buffer,"byteLength":byte_length,"report":report})
            }
            NativeRuntimeOutput::PreparedSave {
                document_id,
                prepared,
            } => {
                let byte_length = prepared.bytes.len();
                let report: Value = serde_json::from_str(&prepared.content_loss.to_json())
                    .expect("valid content-loss JSON");
                let buffer = retain_buffer(host, prepared.bytes.into_vec())?;
                json!({"ok":true,"kind":"preparedSave","documentId":document_id,"buffer":buffer,"byteLength":byte_length,
                "token":prepared.token,"revision":prepared.revision,"report":report,"caretSaved":prepared.caret_saved,
                "caretPreservedFromSource":prepared.caret_preserved_from_source,"caretPolicy":prepared.caret_policy})
            }
            NativeRuntimeOutput::SaveStatus {
                document_id,
                status,
            } => {
                json!({"ok":true,"kind":"saveStatus","documentId":document_id,"isDirty":status.dirty,"status":status})
            }
            NativeRuntimeOutput::Cancelled => json!({"ok":true,"kind":"cancelled"}),
            NativeRuntimeOutput::Skipped(reason) => {
                json!({"ok":true,"kind":"skipped","reason":reason})
            }
        })
    })();
    match result {
        Ok(value) => value,
        Err(error) => {
            let mut value = json!({"ok":false,"code":error.code(),"error":error.to_string()});
            if let Some((document_id, token)) = cancel {
                if let Some(runtime) = host.workers.get_mut(&worker) {
                    let cleanup = worker_submit_result(
                        runtime.try_submit(NativeRuntimeCommand::CancelSave { document_id, token }),
                    );
                    value["saveCleanup"] = cleanup;
                }
            }
            value
        }
    }
}

fn next_handle() -> Result<u64, NativeHostError> {
    rhwp_codec_resource::atomic::try_update_u64(
        &NEXT_HANDLE,
        Ordering::Relaxed,
        Ordering::Relaxed,
        |id| id.checked_add(1),
    )
    .map_err(|_| NativeHostError::LimitExceeded("handle space exhausted".into()))
}

pub(crate) fn response(f: impl FnOnce() -> Result<Value, NativeHostError>) -> *mut c_char {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    let value = match result {
        Ok(Ok(value)) => value,
        Ok(Err(error)) => json!({"ok":false,"code":error.code(),"error":error.to_string()}),
        Err(_) => {
            // Discard possibly partial synchronous mutations. Worker shutdown
            // is asynchronous: retain its handle until status/release proves
            // no thread can still execute code from the shared library.
            HOST.with(|host| {
                let mut host = host.borrow_mut();
                host.sessions.clear();
                host.buffers.clear();
                host.buffer_bytes = 0;
                for worker in host.workers.values_mut() {
                    worker.close();
                }
                host.close_presentation_sources();
            });
            json!({"ok":false,"code":"panic","error":"native host panicked; sessions and buffers invalidated, workers closing; wait for workerStatus and workerRelease before unloading"})
        }
    };
    CString::new(value.to_string())
        .expect("JSON escapes NUL")
        .into_raw()
}

/// # Safety
/// 비어 있지 않은 입력은 호출 동안 읽을 수 있는 `len` 바이트를 가리켜야 한다.
unsafe fn input<'a>(ptr: *const u8, len: usize, limit: usize) -> Result<&'a [u8], NativeHostError> {
    if len > limit {
        return Err(NativeHostError::LimitExceeded(
            "input exceeds byte limit".into(),
        ));
    }
    if len == 0 {
        return Ok(&[]);
    }
    if ptr.is_null() {
        return Err(NativeHostError::InvalidArgument("null input".into()));
    }
    Ok(unsafe { std::slice::from_raw_parts(ptr, len) })
}

fn invalid_handle() -> NativeHostError {
    NativeHostError::InvalidArgument("unknown, closed, or wrong-thread handle".into())
}

fn retain_buffer(host: &mut Host, bytes: Vec<u8>) -> Result<u64, NativeHostError> {
    let total = host
        .buffer_bytes
        .checked_add(bytes.len())
        .ok_or_else(|| NativeHostError::LimitExceeded("buffer size overflow".into()))?;
    if total > MAX_BUFFER_BYTES || host.buffers.len() >= MAX_BUFFERS {
        return Err(NativeHostError::LimitExceeded(
            "release buffers before requesting more output".into(),
        ));
    }
    let id = next_handle()?;
    host.buffer_bytes = total;
    host.buffers.insert(id, bytes);
    Ok(id)
}

fn picture_original_result(
    host: &mut Host,
    original: NativePictureOriginal,
) -> Result<Value, NativeHostError> {
    let byte_length = original.bytes.len();
    let buffer = retain_buffer(host, original.bytes.into_vec())?;
    Ok(
        json!({"ok":true,"kind":"pictureOriginal","buffer":buffer,"byteLength":byte_length,"mimeType":original.mime_type,"extension":original.extension}),
    )
}

fn frame_result(
    host: &mut Host,
    frame: rhwp_core::native_host::NativeFrame,
) -> Result<Value, NativeHostError> {
    let pixels = frame.pixels;
    let metadata = (
        pixels.width,
        pixels.height,
        pixels.stride,
        pixels.bytes.len(),
    );
    let buffer = retain_buffer(host, pixels.bytes)?;
    Ok(
        json!({"ok":true,"buffer":buffer,"width":metadata.0,"height":metadata.1,
        "stride":metadata.2,"byteLength":metadata.3,"revision":frame.revision,
        "fontGeneration":frame.font_generation,"originX":frame.origin_x,"originY":frame.origin_y,
        "pixelFormat":"rgba8Premultiplied","colorSpace":"srgb"}),
    )
}

#[no_mangle]
pub extern "C" fn rhwp_session_capabilities() -> *mut c_char {
    response(|| {
        let mut capabilities = json!({"ok":true,"abiVersion":1,"nativeSkia":cfg!(feature="native-skia"),
        "tableCellParagraphCommands":true,
        "tableCellNavigation":true,
        "tableCellTextNavigation":true,
        "basicTextFormatting":true,
        "selectionFormatting":true,
        "createTable":true,
        "maxCreateTableRows":MAX_CREATE_TABLE_ROWS,
        "maxCreateTableColumns":MAX_CREATE_TABLE_COLUMNS,
        "maxCreateTableCells":MAX_CREATE_TABLE_CELLS,
        "renderTiledRegion":cfg!(feature="native-skia"),"rasterCacheControls":cfg!(feature="native-skia"),
        "cooperativeTiledCancellation":cfg!(feature="native-skia"),"presentation":crate::presentation::capabilities(),"gpuGl":crate::gpu_gl::capabilities(),
        "recoveryOpen":true,
        "tableCellTextClipboard":true,
        "atomicImeEdits":true,
        "imeParagraphBreaks":true,
        "workerTextSearch":true,
        "workerWait":true,
        "replaceAllMatches":true,
        "accessibilityCellLayout":true,
        "accessibilityPageSnapshots":true,
        "worker":true,"maxWorkers":4,"hostRequests":true,"viewState":true,"accessibilitySnapshots":true,"threadAffine":true,"maxSessions":MAX_SESSIONS,"maxDocumentBytes":MAX_DOCUMENT_BYTES,
        "maxRequestBytes":MAX_REQUEST_BYTES,"maxBufferBytes":MAX_BUFFER_BYTES,
        "livePdfExport":cfg!(feature="native-skia"),
        "maxLivePdfPages":rhwp_core::native_host::runtime::MAX_LIVE_PDF_PAGES,
        "maxLivePdfBytes":rhwp_core::native_host::runtime::MAX_LIVE_PDF_BYTES,
        "pixelFormat":"rgba8Premultiplied","colorSpace":"srgb"});
        // Query the linked core. Cargo can unify features with another
        // workspace member even when the FFI defaults were disabled.
        capabilities["pdfImportSupport"] = json!(rhwp_core::pdf_support::pdf_import_support());
        capabilities["gpuMetal"] = json!({
            "available": cfg!(all(feature = "native-skia-metal", any(target_os = "macos", target_os = "ios")))
        });
        capabilities["taggedPdf"] = cfg!(feature = "native-skia").into();
        capabilities["renderPatch"] = cfg!(feature = "native-skia").into();
        // Accepted workerOpen `pdfLayout` values. Empty when PDF import is not built in.
        capabilities["pdfImportLayouts"] = json!(rhwp_core::native_host::pdf_import_layouts());
        capabilities["maxPatchDimension"] = rhwp_core::native_host::MAX_PATCH_DIMENSION.into();
        capabilities["maxPatchPixels"] = rhwp_core::native_host::MAX_PATCH_PIXELS.into();
        capabilities["richClipboardFragments"] = true.into();
        capabilities["maxClipboardFragmentBytes"] = MAX_FRAGMENT_BYTES.into();
        capabilities["tableCellParagraphSelection"] = true.into();
        capabilities["tableObjectProperties"] = true.into();
        capabilities["documentHtmlExport"] = true.into();
        capabilities["maxDocumentMarkupBytes"] =
            rhwp_core::native_host::runtime::MAX_DOCUMENT_MARKUP_BYTES.into();
        capabilities["documentDocxExport"] = true.into();
        capabilities["pageSetup"] = true.into();
        capabilities["pageBorderFill"] = true.into();
        capabilities["watermarkEdit"] = true.into();
        capabilities["storyTextEditing"] = true.into();
        capabilities["documentQuery"] = true.into();
        capabilities["referenceEditing"] = true.into();
        capabilities["storySearch"] = true.into();
        capabilities["shapeKinds"] = true.into();
        capabilities["inlineEquation"] = true.into();
        capabilities["memoEditing"] = true.into();
        capabilities["sectionEditing"] = true.into();
        capabilities["styleEditing"] = true.into();
        capabilities["tableTools"] = true.into();
        capabilities["objectArrange"] = true.into();
        capabilities["tableGridEditing"] = true.into();
        capabilities["insertTextControls"] = true.into();
        capabilities["wordEditing"] = true.into();
        capabilities["documentEdgeMovement"] = true.into();
        capabilities["tabKeyCommands"] = true.into();
        capabilities["overwriteTyping"] = true.into();
        capabilities["htmlObjectPaste"] = true.into();
        capabilities["maxHtmlObjectBytes"] = MAX_HTML_OBJECT_BYTES.into();
        capabilities["workerClearCaches"] = true.into();
        capabilities["workerBackgroundPdf"] = cfg!(feature = "native-skia").into();
        capabilities["workerSearchTextPage"] = true.into();
        capabilities["maxReplaceAllMatches"] = MAX_REPLACE_ALL_MATCHES.into();
        capabilities["workerBackgroundSave"] = true.into();
        capabilities["exportRecoverySnapshot"] = true.into();
        capabilities["workerOpenViewport"] = true.into();
        capabilities["pageSizes"] = true.into();
        capabilities["accessibilityPageTextRanges"] = true.into();
        capabilities["formControls"] = true.into();
        capabilities["accessibilitySemantics"] = true.into();
        capabilities["maxPageSizes"] = rhwp_core::native_host::MAX_PAGE_SIZES.into();
        capabilities["insertEquation"] = true.into();
        capabilities["maxEquationScriptBytes"] = MAX_EQUATION_SCRIPT_BYTES.into();
        capabilities["minEquationFontSize"] = MIN_EQUATION_FONT_SIZE.into();
        capabilities["maxEquationFontSize"] = MAX_EQUATION_FONT_SIZE.into();
        capabilities["equationColor"] = true.into();
        capabilities["characterFontColorFormatting"] = true.into();
        capabilities["characterDecorationFormatting"] = true.into();
        capabilities["characterHighlightFormatting"] = true.into();
        capabilities["systemFontFamilies"] = cfg!(feature = "native-skia").into();
        capabilities["textUnitSelection"] = true.into();
        capabilities["insertShape"] = true.into();
        capabilities["minShapeSize"] = MIN_SHAPE_SIZE.into();
        capabilities["maxShapeSize"] = MAX_SHAPE_SIZE.into();
        capabilities["paragraphStyles"] = true.into();
        capabilities["insertPicture"] = true.into();
        capabilities["maxPictureBytes"] = MAX_PICTURE_BYTES.into();
        capabilities["exportPictureOriginal"] = true.into();
        capabilities["tableCellSelection"] = true.into();
        capabilities["tableCellGridRange"] = true.into();
        capabilities["tableCellSelectionSummary"] = true.into();
        capabilities["textShapeFormatting"] = true.into();
        capabilities["tableCellAppearance"] = true.into();
        capabilities["nonContiguousTableCells"] = true.into();
        capabilities["deleteTableAndPictureObjects"] = true.into();
        capabilities["editableObjectAt"] = true.into();
        capabilities["pictureObjectProperties"] = true.into();
        capabilities["picturePlacement"] = true.into();
        capabilities["movePictureObject"] = true.into();
        capabilities["shapePlacement"] = true.into();
        capabilities["maxPictureObjectSize"] = MAX_PICTURE_SIZE.into();
        capabilities["pictureObjectDescription"] = true.into();
        capabilities["maxPictureDescriptionUtf16"] =
            rhwp_core::document_core::queries::object_description::MAX_OBJECT_DESCRIPTION_CHARS
                .into();
        Ok(capabilities)
    })
}

/// 문서 길이가 0이면 내장 템플릿으로 새 문서를 만든다.
/// # Safety
/// data/password는 각각 지정 길이만큼 읽을 수 있는 영역이어야 한다.
#[no_mangle]
pub unsafe extern "C" fn rhwp_session_open(
    data: *const u8,
    len: usize,
    password: *const u8,
    password_len: usize,
) -> *mut c_char {
    response(|| {
        let bytes = unsafe { input(data, len, MAX_DOCUMENT_BYTES)? };
        let password = unsafe { input(password, password_len, 4096)? };
        HOST.with(|host| {
            let mut host = host.borrow_mut();
            if host.sessions.len() >= MAX_SESSIONS {
                return Err(NativeHostError::LimitExceeded(
                    "too many open sessions".into(),
                ));
            }
            if bytes.is_empty() && !password.is_empty() {
                return Err(NativeHostError::InvalidArgument(
                    "new document does not accept password".into(),
                ));
            }
            let session = if bytes.is_empty() {
                NativeDocumentSession::new_blank()?
            } else {
                NativeDocumentSession::open_bytes(
                    bytes,
                    (!password.is_empty()).then_some(password),
                )?
            };
            let id = next_handle()?;
            let page_count = session.document().page_count();
            host.sessions
                .insert(id, ManagedSession::View(Box::new(session)));
            Ok(json!({"ok":true,"handle":id,"pageCount":page_count,"revision":0}))
        })
    })
}

/// # Safety
/// request는 호출 중 읽을 수 있는 request_len 바이트의 UTF-8 JSON이어야 한다.
#[no_mangle]
pub unsafe extern "C" fn rhwp_session_request(
    handle: u64,
    request: *const u8,
    request_len: usize,
) -> *mut c_char {
    response(|| {
        let bytes = unsafe { input(request, request_len, MAX_REQUEST_BYTES)? };
        let request: Request = serde_json::from_slice(bytes)
            .map_err(|_| NativeHostError::InvalidArgument("invalid native request JSON".into()))?;
        HOST.with(|host| {
            let mut host = host.borrow_mut();
            if let Request::ExportPictureOriginal { expected_revision, address, max_output_bytes } = request {
                let limit = max_output_bytes.unwrap_or(MAX_BUFFER_BYTES);
                if !(1..=MAX_BUFFER_BYTES).contains(&limit) {
                    return Err(NativeHostError::InvalidArgument("invalid original image byte limit".into()));
                }
                let record = host.sessions.get(&handle).ok_or_else(invalid_handle)?;
                let original = record.session().picture_original(expected_revision, &address, limit, |bytes| {
                    host.buffers.len() < MAX_BUFFERS && bytes <= MAX_BUFFER_BYTES.saturating_sub(host.buffer_bytes)
                })?;
                let mut value = picture_original_result(&mut host, original)?;
                value["revision"] = json!(expected_revision);
                return Ok(value);
            }
            if let Request::BeginEdit { selection, expected_revision } = request {
                return host.begin_edit(handle, expected_revision, selection);
            }
            // A form control is changed without a caret, so it may be the first edit.
            if let Request::ExecuteCommand { command: NativeEditCommand::SetFormControl { form, .. }, expected_revision } = &request {
                if let Some(ManagedSession::View(session)) = host.sessions.get(&handle) {
                    let selection = form_edit_selection(session, form)?;
                    host.begin_edit(handle, *expected_revision, selection)?;
                }
            }
            let record = host.sessions.get_mut(&handle).ok_or_else(invalid_handle)?;
            let session = record.session();
            match request {
                Request::Accessibility { request, selection } => {
                    let selection = selection.as_ref().or_else(|| match &*record {
                        ManagedSession::Edit(editor) => Some(editor.selection()),
                        ManagedSession::View(_) => None,
                    });
                    Ok(json!({"ok":true,"snapshot":session.accessibility_snapshot(&request, selection)?}))
                }
                Request::ExecuteCommand {command,expected_revision}=>{
                    let (result,moved)=record.editor_mut()?.execute_command_with_picture(expected_revision,command)?;
                    let mut reply=json!({"ok":true,"outcome":result.outcome,"preferredX":result.preferred_x,"object":result.object});
                    if let Some(address)=moved {reply["movedPicture"]=json!(address);}
                    Ok(reply)
                },
                Request::SelectionFormatting {expected_revision, font_generation, selection}=>{
                    let formatting=record.editor_mut()?.selection_formatting(expected_revision,font_generation,&selection)?;
                    Ok(json!({"ok":true,"kind":"selectionFormatting","revision":expected_revision,
                        "fontGeneration":font_generation,"selection":selection,"formatting":formatting}))
                },
                Request::ParagraphStyles { expected_revision, selection } => {
                    let styles = record.editor_mut()?.paragraph_styles(expected_revision, &selection)?;
                    Ok(json!({"ok":true,"kind":"paragraphStyles","revision":expected_revision,
                        "selection":selection,"currentStyleId":styles.current_style_id,"styles":styles.styles}))
                },
                Request::PageBorderFill { expected_revision, page } => {
                    let border_fill = session.page_border_fill(expected_revision, page)?;
                    Ok(json!({"ok":true,"kind":"pageBorderFill","revision":expected_revision,"borderFill":border_fill}))
                },
                Request::Watermark { expected_revision, page } => {
                    let watermark = session.watermark(expected_revision, page)?;
                    Ok(json!({"ok":true,"kind":"watermark","revision":expected_revision,"watermark":watermark}))
                },
                Request::PageSetup { expected_revision, page, section } => {
                    let page_setup = session.page_setup(expected_revision, page, section)?;
                    Ok(json!({"ok":true,"kind":"pageSetup","revision":expected_revision,"pageSetup":page_setup}))
                },
                Request::TableObject {expected_revision, position, page}=>{
                    let table=session.table_object(expected_revision,&position,page)?;
                    Ok(json!({"ok":true,"kind":"tableObject","revision":expected_revision,
                        "fontGeneration":session.font_generation(),"page":page,"table":table}))
                },
                Request::TextShape { expected_revision, selection, cell_block, cells } => {
                    let (values, editable) = record.editor_mut()?.text_shape_for_cells(expected_revision, &selection, cell_block, &cells)?;
                    Ok(json!({"ok":true,"kind":"textShape","revision":expected_revision,"values":values,"editable":editable}))
                },
                Request::TableCellAppearance { expected_revision, selection, all, cells } => {
                    let appearance = session.table_cell_appearance_for_cells(expected_revision, &selection, all, &cells)?;
                    Ok(json!({"ok":true,"kind":"tableCellAppearance","revision":expected_revision,"appearance":appearance}))
                },
                Request::TableCellSelection { expected_revision, font_generation, page, anchor, focus, point, grid_range, summary_only, outer_border_tolerance, movement, extend, all, cells } => {
                    let selection = session.table_cell_selection(expected_revision, NativeTableCellQuery {
                        font_generation, page, anchor, focus, point, grid_range, summary_only, outer_border_tolerance, movement, extend, all, cells,
                    })?;
                    Ok(json!({"ok":true,"kind":"tableCellSelection","revision":expected_revision,
                        "fontGeneration":font_generation,"page":page,"selection":selection}))
                },
                Request::SystemFontFamilies { expected_revision } => {
                    let families = session.system_font_families(expected_revision)?;
                    Ok(json!({"ok":true,"kind":"systemFontFamilies","revision":expected_revision,
                        "families":families}))
                },
                Request::ReplaceAllMatches {expected_revision, request, text}=>{
                    let result=record.editor_mut()?.replace_all_matches(expected_revision,&request,&text)?;
                    Ok(json!({"ok":true,"kind":"replaceAllMatches","result":result}))
                },
                Request::ImeContext {expected_revision}=>Ok(json!({"ok":true,"context":record.editor_mut()?.ime_context(expected_revision)?})),
                Request::ImeEditContext {expected_revision}=>Ok(json!({"ok":true,"context":record.editor_mut()?.ime_edit_context(expected_revision)?})),
                Request::ApplyImeEdit {expected_revision, expected, edit}=>Ok(edit_result(record.editor_mut()?.apply_ime_edit(expected_revision,&expected,edit)?)),
                Request::CopySelection {expected_revision}=>Ok(json!({"ok":true,"kind":"clipboard","payload":record.editor_mut()?.copy_selection(expected_revision)?,"outcome":null})),
                Request::CutSelection {expected_revision}=>{
                    let (payload,outcome)=record.editor_mut()?.cut_selection(expected_revision)?;
                    Ok(json!({"ok":true,"kind":"clipboard","payload":payload,"outcome":outcome}))
                },
                Request::PasteText {text,expected_revision}=>Ok(edit_result(record.editor_mut()?.paste_text(expected_revision,&text)?)),
                Request::PasteHtml {html,expected_revision}=>Ok(edit_result(record.editor_mut()?.paste_html(expected_revision,&html)?)),
                Request::PrepareSave { format } => {
                    let prepared = record.prepare_save(format)?;
                    let caret_saved = prepared.caret_saved();
                    let caret_preserved = prepared.caret_preserved_from_source();
                    let caret_policy = prepared.caret_policy();
                    let (bytes,report,revision,token) = prepared.into_parts();
                    let report: Value = serde_json::from_str(&report.to_json()).expect("content-loss report is valid JSON");
                    let byte_length = bytes.len();
                    let buffer = match retain_buffer(&mut host, bytes) {
                        Ok(buffer) => buffer,
                        Err(error) => {
                            host.sessions.get_mut(&handle).ok_or_else(invalid_handle)?.cancel_save(token)?;
                            return Err(error);
                        }
                    };
                    Ok(json!({"ok":true,"buffer":buffer,"byteLength":byte_length,"token":token,"revision":revision,"report":report,"caretSaved":caret_saved,"caretPreservedFromSource":caret_preserved,"caretPolicy":caret_policy}))
                }
                Request::AcknowledgeSave { token } => {
                    let status = record.acknowledge_save(token)?;
                    Ok(json!({"ok":true,"isDirty":status.dirty,"status":status}))
                }
                Request::CancelSave { token } => {
                    let status = record.cancel_save(token)?;
                    Ok(json!({"ok":true,"isDirty":status.dirty,"status":status}))
                }
                Request::ExportPictureOriginal { .. } => unreachable!("handled before borrowing session"),
                Request::BeginEdit { .. } => unreachable!("handled before borrowing session"),
                Request::SetSelection { selection, expected_revision } => Ok(edit_result(record.editor_mut()?.set_selection(expected_revision,selection)?)),
                Request::ReplaceSelection { text, expected_revision } => Ok(edit_result(record.editor_mut()?.replace_selection(expected_revision,&text)?)),
                Request::BeginComposition { expected_revision } => Ok(edit_result(record.editor_mut()?.begin_composition(expected_revision)?)),
                Request::UpdateComposition { composition_id, text, expected_revision } => Ok(edit_result(record.editor_mut()?.update_composition(expected_revision,composition_id,&text)?)),
                Request::CommitComposition { composition_id, expected_revision } => Ok(edit_result(record.editor_mut()?.commit_composition(expected_revision,composition_id)?)),
                Request::CancelComposition { composition_id, expected_revision } => Ok(edit_result(record.editor_mut()?.cancel_composition(expected_revision,composition_id)?)),
                Request::FocusLost { policy, expected_revision } => Ok(edit_result(record.editor_mut()?.focus_lost(expected_revision,policy)?)),
                Request::Undo { expected_revision } => Ok(edit_result(record.editor_mut()?.undo(expected_revision)?)),
                Request::Redo { expected_revision } => Ok(edit_result(record.editor_mut()?.redo(expected_revision)?)),
                Request::ClearHistory { expected_revision } => Ok(edit_result(record.editor_mut()?.clear_history(expected_revision)?)),
                Request::HitTest { page, x, y } => Ok(json!({"ok":true,"hit":session.document().native_hit_test(page,x,y)?})),
                Request::Caret { position } => Ok(json!({"ok":true,"caret":session.document().native_caret_rect(&position)?})),
                Request::SelectionRects { selection } => Ok(json!({"ok":true,"rects":session.document().native_selection_rects(&selection)?})),
                Request::MoveVertical { position, direction, preferred_x } => Ok(json!({"ok":true,"movement":session.document().native_move_vertical(&position,direction,preferred_x)?})),
                Request::FontState {} => Ok(json!({"ok":true,"state":session.font_state(),"fontGeneration":session.font_generation()})),
                Request::SetFonts { paths, environment } => {
                    let changed = record.set_fonts(&paths, environment)?;
                    let session = record.session();
                    Ok(json!({"ok":true,"changed":changed,"state":session.font_state(),"fontGeneration":session.font_generation()}))
                }
                Request::IsFrameCurrent { revision, font_generation } => Ok(json!({"ok":true,"current":session.is_frame_current(revision, font_generation)})),
                Request::ClearCaches {} => { session.clear_caches(); Ok(json!({"ok":true})) }
                Request::CacheStats {} => {
                    #[cfg(feature = "native-skia")]
                    { Ok(json!({"ok":true,"stats":session.cache_stats()})) }
                    #[cfg(not(feature = "native-skia"))]
                    { Err(NativeHostError::FeatureDisabled) }
                }
                Request::SetRasterCacheLimit { max_bytes } => {
                    #[cfg(feature = "native-skia")]
                    {
                        session.set_region_cache_limit(max_bytes)?;
                        Ok(json!({"ok":true,"maxBytes":max_bytes}))
                    }
                    #[cfg(not(feature = "native-skia"))]
                    { let _ = max_bytes; Err(NativeHostError::FeatureDisabled) }
                }
                Request::RasterCacheStats {} => {
                    #[cfg(feature = "native-skia")]
                    { Ok(json!({"ok":true,"stats":session.region_cache_stats()})) }
                    #[cfg(not(feature = "native-skia"))]
                    { Err(NativeHostError::FeatureDisabled) }
                }
                Request::Info {} => {
                    let (can_undo,can_redo,composition_id) = record.editing_info();
                    Ok(json!({"ok":true,"pageCount":session.document().page_count(),"revision":session.revision(),"fontGeneration":session.font_generation(),"canUndo":can_undo,"canRedo":can_redo,"compositionId":composition_id,"isDirty":session.is_dirty()}))
                },
                Request::PageSize { page } => Ok(json!({"ok":true,"page":page,"size":session.page_size(page)?})),
                Request::PageSizes { first_page, page_count } => Ok(json!({"ok":true,"firstPage":first_page,"sizes":session.page_sizes(first_page, page_count)?})),
                Request::Render { page, scale } => {
                    let frame = session.render_page(page, scale)?;
                    frame_result(&mut host, frame)
                }
                Request::RenderRegion { page, x, y, width, height, scale }
                | Request::RenderPatch { page, x, y, width, height, scale } => {
                    let region = rhwp_core::renderer::raster_pixels::RasterRegion { x, y, width, height };
                    let frame = if matches!(request, Request::RenderPatch { .. }) {
                        session.render_patch(page, region, scale)?
                    } else {
                        session.render_region(page, region, scale)?
                    };
                    frame_result(&mut host, frame)
                }
                Request::RenderTiledRegion { page, x, y, width, height, scale } => {
                    let frame = session.render_tiled_region(page,
                        rhwp_core::renderer::raster_pixels::RasterRegion { x, y, width, height }, scale)?;
                    frame_result(&mut host, frame)
                }
            }
        })
    })
}

#[no_mangle]
pub extern "C" fn rhwp_session_close(handle: u64) -> *mut c_char {
    response(|| {
        HOST.with(|host| {
            host.borrow_mut()
                .sessions
                .remove(&handle)
                .ok_or_else(invalid_handle)?;
            Ok(json!({"ok":true}))
        })
    })
}

/// # Safety
/// destination은 capacity 바이트만큼 쓸 수 있고 보관 버퍼와 겹치지 않아야 한다.
#[no_mangle]
pub unsafe extern "C" fn rhwp_session_buffer_copy(
    buffer: u64,
    destination: *mut u8,
    capacity: usize,
) -> *mut c_char {
    response(|| {
        HOST.with(|host| {
            let host = host.borrow();
            let bytes = host.buffers.get(&buffer).ok_or_else(invalid_handle)?;
            if capacity < bytes.len() || destination.is_null() {
                return Err(NativeHostError::InvalidArgument(
                    "output buffer is null or too small".into(),
                ));
            }
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), destination, bytes.len());
            }
            Ok(json!({"ok":true,"byteLength":bytes.len()}))
        })
    })
}

#[no_mangle]
pub extern "C" fn rhwp_session_buffer_release(buffer: u64) -> *mut c_char {
    response(|| {
        HOST.with(|host| {
            let mut host = host.borrow_mut();
            let bytes = host.buffers.remove(&buffer).ok_or_else(invalid_handle)?;
            host.buffer_bytes -= bytes.len();
            Ok(json!({"ok":true}))
        })
    })
}
