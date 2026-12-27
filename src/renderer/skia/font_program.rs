//! 선택한 OS face의 실제 SFNT 원본과 collection index를 보존한다.

use skia_safe::{Data, Typeface};
use std::cell::Cell;

/// 선택한 face의 원본 바이트. Skia가 이미 연 원본은 참조만 공유하고,
/// 그런 원본이 없는 플랫폼에서만 이 프로세스가 사본을 소유한다.
pub(super) enum ProgramBytes {
    Shared(Data),
    Owned(Vec<u8>),
}

impl std::ops::Deref for ProgramBytes {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            Self::Shared(data) => data.as_bytes(),
            Self::Owned(bytes) => bytes,
        }
    }
}

impl ProgramBytes {
    /// 다시 여는 face가 붙드는 Data와, 그 때문에 새로 소유하는 바이트 수.
    pub fn into_data(self) -> (Data, usize) {
        match self {
            Self::Shared(data) => (data, 0),
            Self::Owned(bytes) => {
                let owned = bytes.len();
                crate::diagnostics::perf_counters::record_skia_font_source_copy();
                (Data::new_with_owner(bytes), owned)
            }
        }
    }

    pub fn into_vec(self) -> Vec<u8> {
        match self {
            Self::Shared(data) => data.as_bytes().to_vec(),
            Self::Owned(bytes) => bytes,
        }
    }
}

thread_local! {
    static COPY_ONLY: Cell<bool> = const { Cell::new(false) };
}

/// DirectWrite·CoreText처럼 이미 연 원본을 돌려주지 않는 플랫폼의 사본 경로를
/// 다른 OS에서도 검사하는 주입점이다. 현재 스레드의 `run` 안에서만 적용한다.
#[doc(hidden)]
pub fn with_copied_font_programs<T>(run: impl FnOnce() -> T) -> T {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            COPY_ONLY.set(self.0);
        }
    }
    let _restore = Restore(COPY_ONLY.replace(true));
    run()
}

/// 같은 face를 다시 열 바이트와 collection index. Fontconfig face는 파일 매핑을 그대로 쓴다.
pub(super) fn reopenable_program(typeface: &Typeface) -> Option<(ProgramBytes, u32)> {
    if !COPY_ONLY.get() {
        if let Some((data, index)) = typeface.to_existing_font_data() {
            return Some((ProgramBytes::Shared(data), index));
        }
    }
    typeface
        .to_font_bytes()
        .map(|(bytes, index)| (ProgramBytes::Owned(bytes), index))
}

pub(super) fn original_program_order(typeface: &Typeface) -> Option<u8> {
    #[cfg(target_os = "macos")]
    if let Some((bytes, index)) = coretext::original_program(typeface) {
        return Some(program_order(&bytes, index));
    }
    if let Some((data, index)) = typeface.to_existing_font_data() {
        return Some(program_order(data.as_bytes(), index));
    }
    // DWrite's onOpenStream returns the backing IDWriteFontFileStream and
    // IDWriteFontFace::GetIndex, so its original SFNT/TTC identity survives.
    #[cfg(target_os = "windows")]
    if let Some((bytes, index)) = typeface.to_font_bytes() {
        return Some(program_order(&bytes, index));
    }
    None
}

/// Rank the original container, before an OS font manager repacks a TTC face.
pub(super) fn program_order(bytes: &[u8], index: u32) -> u8 {
    if ttf_parser::Face::parse(bytes, index).is_ok_and(|face| face.tables().glyf.is_some()) {
        u8::from(bytes.get(..4) == Some(b"ttcf"))
    } else if crate::renderer::native_pua_fonts::is_cff_program(bytes, index) {
        2
    } else {
        3
    }
}

/// A matching name alone does not establish the identity of an installed face.
pub(super) fn same_program_tables(typeface: &Typeface, bytes: &[u8], index: u32) -> bool {
    let Ok(face) = ttf_parser::Face::parse(bytes, index) else {
        return false;
    };
    let Some(tags) = typeface.read_table_tags() else {
        return false;
    };
    let source = face.raw_face();
    source.table_records.len() as usize == tags.len()
        && tags.iter().all(|tag| {
            typeface.copy_table_data(*tag).is_some_and(|actual| {
                source.table(ttf_parser::Tag(*tag)) == Some(actual.as_bytes())
            })
        })
}

pub(super) fn typeface_program_bytes(typeface: &Typeface) -> Option<(ProgramBytes, u32)> {
    // CoreText의 stream은 같은 테이블을 다른 SFNT 컨테이너로 재포장할 수 있다.
    // 이름만으로 원본을 고르지 않고 모든 테이블이 같은 로컬 파일만 원본으로 인정한다.
    #[cfg(target_os = "macos")]
    if let Some((bytes, index)) = coretext::original_program(typeface) {
        return Some((ProgramBytes::Owned(bytes), index));
    }
    reopenable_program(typeface)
}

#[cfg(target_os = "macos")]
mod coretext {
    use super::Typeface;
    use std::{
        ffi::{c_char, c_void, CString, OsString},
        io::Read,
        os::unix::ffi::OsStringExt,
        path::PathBuf,
    };

    const UTF8: u32 = 0x0800_0100;
    const MAX_BYTES: u64 = 32 * 1024 * 1024;
    const MAX_FACES: u32 = 64;

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringCreateWithCString(
            allocator: *const c_void,
            value: *const c_char,
            encoding: u32,
        ) -> *const c_void;
        fn CFRelease(value: *const c_void);
        fn CFGetTypeID(value: *const c_void) -> usize;
        fn CFEqual(a: *const c_void, b: *const c_void) -> u8;
        fn CFURLGetTypeID() -> usize;
        fn CFURLCopyScheme(url: *const c_void) -> *const c_void;
        fn CFURLGetFileSystemRepresentation(
            url: *const c_void,
            resolve: u8,
            buffer: *mut u8,
            length: isize,
        ) -> u8;
    }
    #[link(name = "CoreText", kind = "framework")]
    unsafe extern "C" {
        static kCTFontURLAttribute: *const c_void;
        fn CTFontCreateWithName(
            name: *const c_void,
            size: f64,
            matrix: *const c_void,
        ) -> *const c_void;
        fn CTFontCopyAttribute(font: *const c_void, attribute: *const c_void) -> *const c_void;
    }

    struct Owned(*const c_void);
    impl Owned {
        fn new(value: *const c_void) -> Option<Self> {
            (!value.is_null()).then_some(Self(value))
        }
        fn string(value: &str) -> Option<Self> {
            let value = CString::new(value).ok()?;
            // Create 규칙으로 받은 객체만 Owned가 해제한다.
            Self::new(unsafe { CFStringCreateWithCString(std::ptr::null(), value.as_ptr(), UTF8) })
        }
    }
    impl Drop for Owned {
        fn drop(&mut self) {
            unsafe { CFRelease(self.0) };
        }
    }

    fn source_path(typeface: &Typeface) -> Option<PathBuf> {
        let name = Owned::string(&typeface.post_script_name()?)?;
        let font = Owned::new(unsafe { CTFontCreateWithName(name.0, 0.0, std::ptr::null()) })?;
        let url = Owned::new(unsafe { CTFontCopyAttribute(font.0, kCTFontURLAttribute) })?;
        if unsafe { CFGetTypeID(url.0) != CFURLGetTypeID() } {
            return None;
        }
        let scheme = Owned::new(unsafe { CFURLCopyScheme(url.0) })?;
        let file = Owned::string("file")?;
        if unsafe { CFEqual(scheme.0, file.0) } == 0 {
            return None;
        }
        let mut buffer = vec![0; 32768];
        if unsafe {
            CFURLGetFileSystemRepresentation(url.0, 1, buffer.as_mut_ptr(), buffer.len() as isize)
        } == 0
        {
            return None;
        }
        let end = buffer.iter().position(|byte| *byte == 0)?;
        buffer.truncate(end);
        Some(PathBuf::from(OsString::from_vec(buffer)))
    }

    pub(super) fn original_program(typeface: &Typeface) -> Option<(Vec<u8>, u32)> {
        let path = source_path(typeface)?;
        let file = std::fs::File::open(path).ok()?;
        let length = file.metadata().ok()?.len();
        if length == 0 || length > MAX_BYTES {
            return None;
        }
        // metadata 확인 뒤 파일이 바뀌어도 읽기 상한은 유지한다.
        let mut bytes = Vec::new();
        file.take(MAX_BYTES + 1).read_to_end(&mut bytes).ok()?;
        if bytes.len() as u64 > MAX_BYTES {
            return None;
        }
        let count = ttf_parser::fonts_in_collection(&bytes).unwrap_or(1);
        if count == 0 || count > MAX_FACES {
            return None;
        }
        for index in 0..count {
            if super::same_program_tables(typeface, &bytes, index) {
                return Some((bytes, index));
            }
        }
        None
    }
}
