// Native snapshots may cross threads. The presenter and GDK GL context stay
// on the UI thread, and worker handles remain on the worker's owner thread.
use super::*;
use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::Arc;

pub type ProcAddress = unsafe extern "C" fn(*mut c_void, *const c_char) -> *const c_void;
pub type IsCurrent = unsafe extern "C" fn(*mut c_void, u64) -> i32;
type Create = unsafe extern "C" fn(
    u64,
    u64,
    ProcAddress,
    IsCurrent,
    *mut c_void,
    *const u8,
    usize,
) -> *mut c_char;
type Request = unsafe extern "C" fn(u64, *const u8, usize) -> *mut c_char;
type Presentation = unsafe extern "C" fn(*const u8, usize) -> *mut c_char;

#[derive(Clone, Copy)]
pub struct GraphicsApi {
    create: Create,
    request: Request,
    presentation: Presentation,
    free: FreeString,
}

impl GraphicsApi {
    pub(super) unsafe fn load(lib: &Library, free: FreeString) -> Option<Self> {
        unsafe {
            Some(Self {
                create: *lib.get(b"rhwp_gl_presenter_create\0").ok()?,
                request: *lib.get(b"rhwp_gl_presenter_request\0").ok()?,
                presentation: *lib.get(b"rhwp_presentation_request\0").ok()?,
                free,
            })
        }
    }

    pub unsafe fn create(
        &self,
        id: u64,
        proc_addr: ProcAddress,
        current: IsCurrent,
        userdata: *mut c_void,
    ) -> Result<Value> {
        let config = b"{}";
        response(self.free, unsafe {
            (self.create)(
                id,
                1,
                proc_addr,
                current,
                userdata,
                config.as_ptr(),
                config.len(),
            )
        })
    }

    pub fn request(&self, handle: u64, body: Value) -> Result<Value> {
        let request = serde_json::to_vec(&body)?;
        response(self.free, unsafe {
            (self.request)(handle, request.as_ptr(), request.len())
        })
    }
}

pub struct Snapshot {
    pub handle: u64,
    pub api: GraphicsApi,
}

impl Drop for Snapshot {
    fn drop(&mut self) {
        let request = json!({"op":"snapshotRelease","snapshot":self.handle}).to_string();
        let _ = response(self.api.free, unsafe {
            (self.api.presentation)(request.as_ptr(), request.len())
        });
    }
}

pub struct Scene {
    pub snapshot: Arc<Snapshot>,
    pub stamp: Value,
}

#[derive(Default)]
pub(super) struct Scenes {
    generation: u64,
    pages: VecDeque<(Page, Arc<Snapshot>)>,
}

impl Worker {
    pub fn scene(
        &mut self,
        page: Page,
        device_scale: f64,
        stop: &AtomicBool,
    ) -> Result<Option<Scene>> {
        let Some(api) = self.api.graphics else {
            return Ok(None);
        };
        self.scenes.generation = self
            .scenes
            .generation
            .checked_add(1)
            .context("표시 세대 범위를 초과했습니다.")?;
        let stamp = json!({
            "documentId": page.document.target.document_id,
            "revision": page.document.target.revision,
            "fontGeneration": page.document.font_generation,
            "deviceGeneration": 1,
            "viewGeneration": self.scenes.generation,
            "deviceScale": device_scale
        });
        self.api.send(
            json!({"op":"presentationConfigure","worker":self.handle,"stamp":stamp}),
            &[],
        )?;
        self.scenes
            .pages
            .retain(|(old, _)| old.same_document_revision(page));
        let snapshot = if let Some(i) = self
            .scenes
            .pages
            .iter()
            .position(|(saved, _)| saved.same_content(page))
        {
            self.scenes.pages.remove(i).unwrap().1
        } else {
            let result = self.submit(
                json!({
                    "op": "exportRenderSnapshot",
                    "target": page.document.target,
                    "fontGeneration": page.document.font_generation,
                    "page": page.index,
                    "profile": "screen"
                }),
                stop,
            )?;
            Arc::new(Snapshot {
                handle: result["snapshot"]
                    .as_u64()
                    .context("쪽 스냅샷 핸들이 없습니다.")?,
                api,
            })
        };
        self.scenes.pages.push_back((page, snapshot.clone()));
        if self.scenes.pages.len() > 4 {
            self.scenes.pages.pop_front();
        }
        Ok(Some(Scene { snapshot, stamp }))
    }
}
