use crate::native::graphics::{GraphicsApi, Scene};
use crate::viewport::Viewport;
use anyhow::{Context, Result, ensure};
use gtk::{gdk, glib, prelude::*};
use libloading::Library;
use serde_json::json;
use std::ffi::{CStr, c_char, c_void};

// libepoxy is GTK's existing OpenGL dispatch dependency. These are its function pointers.
#[link(name = "epoxy")]
unsafe extern "C" {
    static epoxy_glGenTextures: unsafe extern "C" fn(i32, *mut u32);
    static epoxy_glDeleteTextures: unsafe extern "C" fn(i32, *const u32);
    static epoxy_glBindTexture: unsafe extern "C" fn(u32, u32);
    static epoxy_glTexParameteri: unsafe extern "C" fn(u32, u32, i32);
    static epoxy_glTexImage2D:
        unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void);
    static epoxy_glGenFramebuffers: unsafe extern "C" fn(i32, *mut u32);
    static epoxy_glBindFramebuffer: unsafe extern "C" fn(u32, u32);
    static epoxy_glFramebufferTexture2D: unsafe extern "C" fn(u32, u32, u32, u32, i32);
    static epoxy_glCheckFramebufferStatus: unsafe extern "C" fn(u32) -> u32;
    static epoxy_glDeleteFramebuffers: unsafe extern "C" fn(i32, *const u32);
    static epoxy_glFinish: unsafe extern "C" fn();
}

const TEXTURE_2D: u32 = 0x0DE1;
const FRAMEBUFFER: u32 = 0x8D40;
const COLOR_ATTACHMENT0: u32 = 0x8CE0;
const FRAMEBUFFER_COMPLETE: u32 = 0x8CD5;
const RGBA: u32 = 0x1908;
const RGBA8: i32 = 0x8058;
const UNSIGNED_BYTE: u32 = 0x1401;
const LINEAR: i32 = 0x2601;
const TEXTURE_MIN_FILTER: u32 = 0x2801;
const TEXTURE_MAG_FILTER: u32 = 0x2800;

struct Current(Option<gdk::GLContext>);
impl Current {
    fn enter(context: &gdk::GLContext) -> Result<Self> {
        let before = Self(gdk::GLContext::current());
        context.make_current();
        ensure!(
            gdk::GLContext::current().as_ref() == Some(context),
            "GTK GL 컨텍스트를 활성화할 수 없습니다."
        );
        Ok(before)
    }
}
impl Drop for Current {
    fn drop(&mut self) {
        if let Some(c) = &self.0 {
            c.make_current()
        } else {
            gdk::GLContext::clear_current()
        }
    }
}

type GetProcAddress = unsafe extern "C" fn(*const c_char) -> *const c_void;
type GetCurrentContext = unsafe extern "C" fn() -> *const c_void;

struct GlFunctions {
    api: Option<Library>,
    platform: Option<(Library, GetProcAddress)>,
}

impl GlFunctions {
    fn load(es: bool) -> Result<Self> {
        // GLVND can provide desktop OpenGL without libGL or GLX on an EGL
        // display. GLES core entry points live in libGLESv2, including ES 3.x.
        let libraries: &[&str] = if es {
            &["libGLESv2.so.2"]
        } else {
            &["libOpenGL.so.0", "libGL.so.1"]
        };
        let api = libraries
            .iter()
            .find_map(|name| unsafe { Library::new(name).ok() });
        // Some vendors export extension functions only through the window
        // system's resolver. Ask the provider of the actual current context.
        let platform = [
            ("libEGL.so.1", c"eglGetCurrentContext", c"eglGetProcAddress"),
            (
                "libGLX.so.0",
                c"glXGetCurrentContext",
                c"glXGetProcAddressARB",
            ),
            (
                "libGL.so.1",
                c"glXGetCurrentContext",
                c"glXGetProcAddressARB",
            ),
        ]
        .into_iter()
        .find_map(|(name, get_current, get_proc)| unsafe {
            let library = Library::new(name).ok()?;
            let current = *library
                .get::<GetCurrentContext>(get_current.to_bytes_with_nul())
                .ok()?;
            if current().is_null() {
                return None;
            }
            let resolver = *library
                .get::<GetProcAddress>(get_proc.to_bytes_with_nul())
                .ok()?;
            Some((library, resolver))
        });
        ensure!(
            api.is_some() || platform.is_some(),
            "현재 GL 컨텍스트의 함수를 찾을 수 없습니다."
        );
        Ok(Self { api, platform })
    }
}

// The presenter keeps this callback data until release/abandon; its Box never moves.
unsafe extern "C" fn resolve(user: *mut c_void, name: *const c_char) -> *const c_void {
    if name.is_null() || user.is_null() {
        return std::ptr::null();
    }
    let functions = unsafe { &*(user as *const GlFunctions) };
    let bytes = unsafe { CStr::from_ptr(name) }.to_bytes_with_nul();
    if let Some(api) = &functions.api
        && let Ok(symbol) = unsafe { api.get::<*const c_void>(bytes) }
    {
        return *symbol;
    }
    functions
        .platform
        .as_ref()
        .map_or(std::ptr::null(), |(_, get_proc)| unsafe { get_proc(name) })
}
unsafe extern "C" fn current(_user: *mut c_void, id: u64) -> i32 {
    i32::from(gdk::GLContext::current().is_some_and(|c| c.as_ptr() as usize as u64 == id))
}

struct Target {
    texture: u32,
    fbo: u32,
}
impl Target {
    fn new(width: i32, height: i32) -> Result<Self> {
        let mut target = Self { texture: 0, fbo: 0 };
        // The caller has made the dedicated context current. This allocation is
        // uninitialized storage; native Skia clears and draws the entire target.
        unsafe {
            epoxy_glGenTextures(1, &mut target.texture);
            epoxy_glBindTexture(TEXTURE_2D, target.texture);
            epoxy_glTexParameteri(TEXTURE_2D, TEXTURE_MIN_FILTER, LINEAR);
            epoxy_glTexParameteri(TEXTURE_2D, TEXTURE_MAG_FILTER, LINEAR);
            epoxy_glTexImage2D(
                TEXTURE_2D,
                0,
                RGBA8,
                width,
                height,
                0,
                RGBA,
                UNSIGNED_BYTE,
                std::ptr::null(),
            );
            epoxy_glGenFramebuffers(1, &mut target.fbo);
            epoxy_glBindFramebuffer(FRAMEBUFFER, target.fbo);
            epoxy_glFramebufferTexture2D(
                FRAMEBUFFER,
                COLOR_ATTACHMENT0,
                TEXTURE_2D,
                target.texture,
                0,
            );
            ensure!(
                target.texture != 0
                    && target.fbo != 0
                    && epoxy_glCheckFramebufferStatus(FRAMEBUFFER) == FRAMEBUFFER_COMPLETE,
                "GL 프레임버퍼를 구성할 수 없습니다."
            );
        }
        Ok(target)
    }
}
impl Drop for Target {
    fn drop(&mut self) {
        unsafe {
            epoxy_glDeleteFramebuffers(1, &self.fbo);
            epoxy_glDeleteTextures(1, &self.texture);
        }
    }
}

pub struct GlRenderer {
    context: gdk::GLContext,
    api: GraphicsApi,
    handle: u64,
    _functions: Box<GlFunctions>,
    released: async_channel::Sender<u32>,
    pub device: String,
    pub software: bool,
}

impl GlRenderer {
    pub fn new(widget: &gtk::Widget, api: GraphicsApi) -> Result<Self> {
        let surface = widget
            .native()
            .and_then(|w| w.surface())
            .context("GTK 창 표면이 없습니다.")?;
        let context = surface.create_gl_context()?;
        // Let GDK choose the API shared by the window's renderer. Its desktop
        // minimum is GL 3.2; the GLES path requires at least ES 3.0 for RGBA8.
        context.set_required_version(3, 0);
        context.realize()?;
        let _current = Current::enter(&context)?;
        let es = context.uses_es();
        let version = context.version();
        let api_name = if es { "OpenGL ES" } else { "OpenGL" };
        ensure!(!es || version >= (3, 0), "OpenGL ES 3.0 이상이 필요합니다.");
        let mut functions = Box::new(GlFunctions::load(es)?);
        let result = unsafe {
            api.create(
                context.as_ptr() as usize as u64,
                resolve,
                current,
                (&mut *functions as *mut GlFunctions).cast(),
            )?
        };
        let handle = result["presenter"]
            .as_u64()
            .context("GL presenter 핸들이 없습니다.")?;
        let device = result["info"]["device"]["renderer"]
            .as_str()
            .unwrap_or("OpenGL")
            .to_owned();
        let (released, queue) = async_channel::unbounded::<u32>();
        let owner = context.clone();
        // GDK may release a texture on a render thread. Free its GL name on the
        // main context, after GDK's last reference, even when the document closes.
        glib::spawn_future_local(async move {
            while let Ok(texture) = queue.recv().await {
                if let Ok(_current) = Current::enter(&owner) {
                    unsafe { epoxy_glDeleteTextures(1, &texture) }
                }
            }
            glib::g_debug!("rhwp", "Native OpenGL texture queue drained");
        });
        let device_version = result["info"]["device"]["version"]
            .as_str()
            .unwrap_or(api_name);
        glib::g_debug!(
            "rhwp",
            "Native OpenGL presenter ready: {device} ({device_version})"
        );
        Ok(Self {
            context,
            api,
            handle,
            _functions: functions,
            released,
            device: format!("{device} · {api_name} {}.{}", version.0, version.1),
            software: result["info"]["device"]["softwareRenderer"]
                .as_bool()
                .unwrap_or(false),
        })
    }

    pub fn render(&self, scene: &Scene, view: Viewport) -> Result<gdk::Texture> {
        let _current = Current::enter(&self.context)?;
        let (left, top, right, bottom) = view.pixel_bounds();
        let (width, height) = (right - left, bottom - top);
        let mut target = Target::new(width, height)?;
        let reply = self.api.request(
            self.handle,
            json!({
                "op": "render",
                "stamp": scene.stamp,
                "clearColor": 0xffffffffu32,
                "target": {
                    "contextId": self.context.as_ptr() as usize as u64,
                    "deviceGeneration": 1,
                    "fbo": target.fbo,
                    "width": width,
                    "height": height,
                    "format": "rgba8",
                    "origin": "topLeft",
                    "sampleCount": 0,
                    "stencilBits": 0
                },
                "placements": [{
                    "snapshot": scene.snapshot.handle,
                    "scale": view.scale,
                    "originX": -left,
                    "originY": -top,
                    "backgroundColor": 0xffffff
                }]
            }),
        )?;
        ensure!(
            reply["frame"]["stamp"] == scene.stamp,
            "GL 프레임 버전이 일치하지 않습니다."
        );
        // GTK 4.6's shared-texture API has no fence argument. Complete producer
        // writes before GSK samples the immutable texture in its own GL context.
        unsafe { epoxy_glFinish() };
        let id = std::mem::take(&mut target.texture);
        let released = self.released.clone();
        let texture = unsafe {
            gdk::GLTexture::with_release_func(&self.context, id, width, height, move || {
                let _ = released.try_send(id);
            })
        };
        glib::g_debug!(
            "rhwp",
            "Native OpenGL frame {width}x{height} on {}",
            self.device
        );
        Ok(texture.upcast())
    }
}
impl Drop for GlRenderer {
    fn drop(&mut self) {
        let result = Current::enter(&self.context).and_then(|_current| {
            self.api.request(
                self.handle,
                json!({
                    "op": "release",
                    "contextId": self.context.as_ptr() as usize as u64,
                    "deviceGeneration": 1
                }),
            )
        });
        if result.is_err() {
            let _ = self.api.request(self.handle, json!({"op":"abandon"}));
        }
        glib::g_debug!("rhwp", "Native OpenGL presenter closed");
    }
}
