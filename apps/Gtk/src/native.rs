mod editing;
pub mod graphics;

use crate::file_store::SourceFile;
use crate::viewport::{MAX_FRAME_DIMENSION, Viewport};
use anyhow::{Context, Result, anyhow, bail, ensure};
pub use editing::SelectionRect;
pub use editing::accessibility::PageText;
pub use editing::features::{FormattingValue, ParagraphAlignment, SearchResult};
pub use editing::objects::cell_block::{
    BorderChange, BorderScope, CellAppearance, CellBlockContext, CellChange, FillChange, GridRange,
};
pub use editing::objects::editable::{
    BodyObject, BodyObjectChange, BodyObjectContext, ObjectContext,
};
pub use editing::objects::{
    CharacterAppearance, ObjectCapabilities, OriginalPicture, PictureContext, TableChange,
    TableGridAction, TableLayout, TablePropertyContext,
};
pub use editing::recovery::RecoveryFile;
pub use editing::{Edit, EditReceipt, EditorView, Overlay, PointSelection, Selection};
use libloading::Library;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::ffi::{CStr, c_char};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const MAX_FRAME_BYTES: usize = MAX_FRAME_DIMENSION as usize * MAX_FRAME_DIMENSION as usize * 4;
const POLL_INTERVAL: Duration = Duration::from_millis(4);

type HostRequest = unsafe extern "C" fn(*const u8, usize, *const u8, usize) -> *mut c_char;
type Capabilities = unsafe extern "C" fn() -> *mut c_char;
type CopyBuffer = unsafe extern "C" fn(u64, *mut u8, usize) -> *mut c_char;
type ReleaseBuffer = unsafe extern "C" fn(u64) -> *mut c_char;
type FreeString = unsafe extern "C" fn(*mut c_char);

#[derive(Clone, Copy, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Target {
    document_id: u64,
    revision: u64,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Document {
    #[serde(flatten)]
    target: Target,
    font_generation: u64,
    page_count: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct PageSize {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy)]
pub struct Page {
    document: Document,
    pub index: u32,
    pub size: PageSize,
}

impl Page {
    pub fn same_document_revision(self, other: Self) -> bool {
        self.document.target == other.document.target
            && self.document.font_generation == other.document.font_generation
    }

    pub fn at(self, index: u32, size: PageSize) -> Self {
        Self {
            index,
            size,
            ..self
        }
    }

    pub fn same_content(self, other: Self) -> bool {
        self.index == other.index
            && self.document.target == other.document.target
            && self.document.font_generation == other.document.font_generation
    }

    pub fn count(self) -> u32 {
        self.document.page_count
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FrameInfo {
    #[serde(flatten)]
    target: Target,
    font_generation: u64,
    pixel_format: String,
    color_space: String,
    width: i32,
    height: i32,
    stride: usize,
    byte_length: usize,
    origin_x: i32,
    origin_y: i32,
}

pub struct Frame {
    pub width: i32,
    pub height: i32,
    pub stride: usize,
    pub origin_x: i32,
    pub origin_y: i32,
    pub pixels: Vec<u8>,
}

#[derive(Clone, Copy)]
struct Api {
    request: HostRequest,
    capabilities: Capabilities,
    graphics: Option<graphics::GraphicsApi>,
    copy: CopyBuffer,
    release: ReleaseBuffer,
    free: FreeString,
}

impl Api {
    fn load(path: &Path) -> Result<Self> {
        // The configured shared library must come from a trusted rhwp build. Pin it
        // for the process so native thread-local teardown cannot enter unloaded code.
        unsafe {
            let library = Library::new(path).with_context(|| {
                format!("Native 라이브러리를 열 수 없습니다 ({})", path.display())
            })?;
            let free = *library.get(b"rhwp_string_free\0")?;
            let api = Self {
                graphics: graphics::GraphicsApi::load(&library, free),
                request: *library.get(b"rhwp_native_host_request\0")?,
                capabilities: *library.get(b"rhwp_session_capabilities\0")?,
                copy: *library.get(b"rhwp_session_buffer_copy\0")?,
                release: *library.get(b"rhwp_session_buffer_release\0")?,
                free,
            };
            std::mem::forget(library);
            Ok(api)
        }
    }

    fn response(&self, pointer: *mut c_char) -> Result<Value> {
        response(self.free, pointer)
    }

    fn send(&self, message: Value, data: &[u8]) -> Result<Value> {
        let request = serde_json::to_vec(&message)?;
        let payload = if data.is_empty() {
            std::ptr::null()
        } else {
            data.as_ptr()
        };
        // Request and optional document bytes remain valid for the entire call.
        self.response(unsafe {
            (self.request)(request.as_ptr(), request.len(), payload, data.len())
        })
    }

    fn release_buffer(&self, buffer: u64) -> Result<()> {
        self.response(unsafe { (self.release)(buffer) })?;
        Ok(())
    }
}

fn response(free: FreeString, pointer: *mut c_char) -> Result<Value> {
    ensure!(!pointer.is_null(), "Native 응답이 비어 있습니다.");
    // This ABI returns an owned NUL-terminated UTF-8 JSON string.
    let parsed = unsafe {
        let result = serde_json::from_slice(CStr::from_ptr(pointer).to_bytes());
        (free)(pointer);
        result
    };
    checked(parsed?)
}

fn checked(value: Value) -> Result<Value> {
    ensure!(
        value["ok"].as_bool() == Some(true),
        "{}",
        value["error"]
            .as_str()
            .unwrap_or("Native 요청이 실패했습니다.")
    );
    Ok(value)
}

pub struct Worker {
    api: Api,
    handle: u64,
    active: Option<Document>,
    source: Option<SourceFile>,
    preferred_x: Option<f64>,
    supports_patch: bool,
    supports_wait: bool,
    accessibility: editing::accessibility::Capabilities,
    scenes: graphics::Scenes,
}

impl Worker {
    pub fn create() -> Result<Self> {
        let library = std::env::var_os("RHWP_NATIVE_LIBRARY")
            .map(PathBuf::from)
            .or_else(|| {
                let executable = std::env::current_exe().ok()?;
                let bundled = executable.parent()?.join("librhwp_native_ffi.so");
                bundled.is_file().then_some(bundled)
            })
            .unwrap_or_else(|| PathBuf::from("librhwp_native_ffi.so"));
        let mut api = Api::load(&library)?;
        let capabilities = api.response(unsafe { (api.capabilities)() })?;
        ensure!(
            capabilities["abiVersion"].as_u64() == Some(1)
                && capabilities["worker"].as_bool() == Some(true)
                && capabilities["renderTiledRegion"].as_bool() == Some(true),
            "Native ABI 1의 native-skia 라이브러리가 필요합니다."
        );
        if capabilities["gpuGl"]["hostFboRendering"] != true
            || capabilities["presentation"]["crossThreadHandles"] != true
        {
            api.graphics = None;
        }
        Self::start(
            api,
            capabilities["renderPatch"] == true,
            capabilities["workerWait"] == true,
            editing::accessibility::Capabilities::from_reply(&capabilities),
        )
    }

    pub fn sibling(&self) -> Result<Self> {
        Self::start(
            self.api,
            self.supports_patch,
            self.supports_wait,
            self.accessibility,
        )
    }

    fn start(
        api: Api,
        supports_patch: bool,
        supports_wait: bool,
        accessibility: editing::accessibility::Capabilities,
    ) -> Result<Self> {
        let response = api.send(
            json!({"op": "workerCreate", "config": {"maxOutstanding": 1}}),
            &[],
        )?;
        let handle = response["worker"]
            .as_u64()
            .context("Native worker 핸들이 없습니다.")?;
        Ok(Self {
            api,
            handle,
            scenes: Default::default(),
            active: None,
            source: None,
            preferred_x: None,
            supports_patch,
            supports_wait,
            accessibility,
        })
    }

    fn wait(&self, accepted: Value, stop: &AtomicBool) -> Result<Value> {
        let id = accepted["requestId"]
            .as_u64()
            .context("Native 요청 번호가 없습니다.")?;
        let mut request = json!({"op": "workerPoll", "worker": self.handle});
        if self.supports_wait {
            request["waitMs"] = 10.into();
        }
        loop {
            ensure!(!stop.load(Ordering::Relaxed), "문서 창을 닫았습니다.");
            let mut response = self.api.send(request.clone(), &[])?;
            let completion = response["completion"].take();
            if !completion.is_null() {
                if completion["requestId"].as_u64() != Some(id) {
                    if let Some(buffer) = completion["buffer"].as_u64() {
                        self.api.release_buffer(buffer)?;
                    }
                    bail!("Native 응답이 요청과 일치하지 않습니다.");
                }
                if let Some(cleanup) = completion["saveCleanup"]["requestId"].as_u64() {
                    // A failed prepared-save publication may enqueue token retirement
                    // before the ABI returns the operation error.
                    self.wait(json!({"requestId": cleanup}), &AtomicBool::new(false))?;
                }
                return checked(completion);
            }
            if !self.supports_wait {
                std::thread::sleep(POLL_INTERVAL);
            }
        }
    }

    fn submit(&self, command: Value, stop: &AtomicBool) -> Result<Value> {
        self.wait(
            self.api.send(
                json!({"op": "workerSubmit", "worker": self.handle, "command": command}),
                &[],
            )?,
            stop,
        )
    }

    pub fn open(&mut self, path: &Path, stop: &AtomicBool) -> Result<Page> {
        let (input, source) = SourceFile::open(path)?;
        self.open_bytes(&input, Some(source), stop)
    }

    pub fn open_bytes(
        &mut self,
        input: &[u8],
        source: Option<SourceFile>,
        stop: &AtomicBool,
    ) -> Result<Page> {
        ensure!(!stop.load(Ordering::Relaxed), "문서 창을 닫았습니다.");
        let replace = self.active.map(|document| document.target);
        let mut opened = self.wait(
            self.api.send(
                json!({"op": "workerOpen", "worker": self.handle, "replace": replace}),
                input,
            )?,
            stop,
        )?;
        let document: Document = serde_json::from_value(opened["info"].take())?;
        self.active = Some(document);
        self.source = source;
        self.preferred_x = None;
        self.page(0, stop)
    }

    pub fn new_blank(&mut self, stop: &AtomicBool) -> Result<Page> {
        let replace = self.active.map(|document| document.target);
        let mut response = self.submit(json!({"op": "new", "replace": replace}), stop)?;
        let document: Document = serde_json::from_value(response["info"].take())?;
        self.active = Some(document);
        self.source = None;
        self.preferred_x = None;
        self.page(0, stop)
    }

    pub fn page(&self, index: u32, stop: &AtomicBool) -> Result<Page> {
        let document = self.active.context("열린 문서가 없습니다.")?;
        ensure!(index < document.page_count, "표시할 쪽이 없습니다.");
        let mut response = self.submit(
            json!({"op": "pageSize", "target": document.target, "page": index}),
            stop,
        )?;
        ensure!(
            serde_json::from_value::<Target>(response["target"].take())? == document.target
                && response["page"].as_u64() == Some(u64::from(index)),
            "쪽 크기 응답이 요청과 일치하지 않습니다."
        );
        let size: PageSize = serde_json::from_value(response["size"].take())?;
        ensure!(
            (0.0..=1_000_000.0).contains(&size.width)
                && size.width > 0.0
                && (0.0..=1_000_000.0).contains(&size.height)
                && size.height > 0.0,
            "쪽 크기가 올바르지 않습니다."
        );
        Ok(Page {
            document,
            index,
            size,
        })
    }

    pub fn close_document(&mut self, stop: &AtomicBool) -> Result<()> {
        self.scenes = Default::default();
        if let Some(document) = self.active {
            self.submit(
                json!({"op": "closeDocument", "target": document.target}),
                stop,
            )?;
            self.active = None;
            self.source = None;
            self.preferred_x = None;
        }
        Ok(())
    }

    pub fn render(&self, page: Page, viewport: Viewport, stop: &AtomicBool) -> Result<Frame> {
        self.render_pixels(page, viewport, stop, "renderTiledRegion")
    }

    pub fn render_typing_band(
        &self,
        page: Page,
        viewport: Viewport,
        stop: &AtomicBool,
    ) -> Result<Frame> {
        let op = if self.supports_patch {
            "renderPatch"
        } else {
            "renderTiledRegion"
        };
        self.render_pixels(page, viewport, stop, op)
    }

    fn render_pixels(
        &self,
        page: Page,
        viewport: Viewport,
        stop: &AtomicBool,
        op: &str,
    ) -> Result<Frame> {
        let response = self.submit(
            json!({
                "op": op, "target": page.document.target,
                "fontGeneration": page.document.font_generation, "page": page.index,
                "region": viewport.region, "scale": viewport.scale,
            }),
            stop,
        )?;
        let buffer = response["buffer"]
            .as_u64()
            .context("Native 픽셀 버퍼가 없습니다.")?;
        let copied = self.copy_frame(buffer, response, page, viewport);
        let released = self.api.release_buffer(buffer);
        let frame = copied?;
        released?;
        Ok(frame)
    }

    fn copy_frame(
        &self,
        buffer: u64,
        response: Value,
        page: Page,
        viewport: Viewport,
    ) -> Result<Frame> {
        let frame: FrameInfo = serde_json::from_value(response)?;
        ensure!(
            frame.target == page.document.target
                && frame.font_generation == page.document.font_generation,
            "픽셀 응답의 문서 버전이 일치하지 않습니다."
        );
        ensure!(
            frame.pixel_format == "rgba8Premultiplied" && frame.color_space == "srgb",
            "지원하지 않는 픽셀 형식입니다."
        );
        ensure!(
            (1..=MAX_FRAME_DIMENSION).contains(&frame.width)
                && (1..=MAX_FRAME_DIMENSION).contains(&frame.height)
                && frame.stride >= frame.width as usize * 4
                && frame.byte_length <= MAX_FRAME_BYTES
                && frame.stride.checked_mul(frame.height as usize) == Some(frame.byte_length)
                && viewport.matches_pixels(
                    frame.origin_x,
                    frame.origin_y,
                    frame.width,
                    frame.height
                ),
            "Native 픽셀 버퍼의 크기 또는 원점이 올바르지 않습니다."
        );
        let mut pixels = vec![0; frame.byte_length];
        let copied = self
            .api
            .response(unsafe { (self.api.copy)(buffer, pixels.as_mut_ptr(), pixels.len()) })?;
        ensure!(
            copied["byteLength"].as_u64() == Some(pixels.len() as u64),
            "Native 픽셀 복사가 완료되지 않았습니다."
        );
        Ok(Frame {
            width: frame.width,
            height: frame.height,
            stride: frame.stride,
            origin_x: frame.origin_x,
            origin_y: frame.origin_y,
            pixels,
        })
    }

    fn finish(&self) -> Result<()> {
        let mut status = self
            .api
            .send(json!({"op": "workerClose", "worker": self.handle}), &[])?;
        while !status["isFinished"]
            .as_bool()
            .ok_or_else(|| anyhow!("Native worker 상태가 올바르지 않습니다."))?
        {
            std::thread::sleep(POLL_INTERVAL);
            status = self
                .api
                .send(json!({"op": "workerStatus", "worker": self.handle}), &[])?;
        }
        self.api
            .send(json!({"op": "workerRelease", "worker": self.handle}), &[])?;
        Ok(())
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        if let Err(error) = self.finish() {
            eprintln!("Native 문서 worker 종료 오류: {error:#}");
        }
    }
}
