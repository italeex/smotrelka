use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_uchar};
use std::path::Path;

use libloading::{Library, Symbol};
use vision_core::{CoreError, Frame, VisionResult};

type LoadFn = unsafe extern "C" fn(*const c_uchar, u64) -> c_int;
type ModelsFn = unsafe extern "C" fn() -> c_int;
type LastErrorFn = unsafe extern "C" fn() -> *const c_char;
type DescribeFn = unsafe extern "C" fn(
    *const c_uchar,
    c_int,
    c_int,
    *const c_char,
    *const c_char,
    *const c_char,
    *mut c_char,
    c_int,
) -> c_int;
type SetThreadsFn = unsafe extern "C" fn(c_int);
type ResetFn = unsafe extern "C" fn();

const INITIAL_BUFFER: usize = 16 * 1024 * 1024;

/// Owns the loaded `libcactus` shared library and the raw C entry points.
pub struct Engine {
    _lib: Library,
    load: LoadFn,
    models: ModelsFn,
    last_error: LastErrorFn,
    describe: DescribeFn,
    set_threads: Option<SetThreadsFn>,
    reset: Option<ResetFn>,
}

impl Engine {
    pub fn new(dll: &Path) -> Result<Self, CoreError> {
        unsafe {
            let lib = Library::new(dll).map_err(|e| {
                CoreError::Backend(format!(
                    "cannot load libcactus dynamic library from {}: {e}",
                    dll.display()
                ))
            })?;
            let load = Self::sym(&lib, b"cactus_load\0")?;
            let models = Self::sym(&lib, b"cactus_models\0")?;
            let last_error = Self::sym(&lib, b"cactus_last_error\0")?;
            let describe = Self::sym(&lib, b"cactus_describe\0")?;
            let set_threads = lib.get::<SetThreadsFn>(b"cactus_set_threads\0").ok().map(|s| *s);
            let reset = lib.get::<ResetFn>(b"cactus_reset\0").ok().map(|s| *s);
            Ok(Engine {
                _lib: lib,
                load,
                models,
                last_error,
                describe,
                set_threads,
                reset,
            })
        }
    }

    unsafe fn sym<T: Copy>(lib: &Library, name: &[u8]) -> Result<T, CoreError> {
        let sym: Symbol<T> = lib.get(name).map_err(|e| {
            CoreError::Backend(format!(
                "libcactus is missing required symbol {}: {e}",
                String::from_utf8_lossy(&name[..name.len() - 1])
            ))
        })?;
        Ok(*sym)
    }

    pub fn load_weights(&self, path: &Path) -> Result<(), CoreError> {
        crate::paths::ensure_weights(path)?;
        let data = std::fs::read(path)?;
        let rc = unsafe { (self.load)(data.as_ptr(), data.len() as u64) };
        if rc < 0 {
            return Err(CoreError::Backend(self.last_error()));
        }
        let models = unsafe { (self.models)() };
        if models & 4 == 0 {
            return Err(CoreError::Backend(format!(
                "the archive is not a Mirage vision model (cactus_models bits = {models})"
            )));
        }
        Ok(())
    }

    pub fn last_error(&self) -> String {
        unsafe {
            let p = (self.last_error)();
            if p.is_null() {
                return String::new();
            }
            CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }

    pub fn set_threads(&self, threads: usize) {
        if let Some(f) = self.set_threads {
            unsafe { f(threads as c_int) }
        }
    }

    #[allow(dead_code)]
    pub fn reset(&self) {
        if let Some(f) = self.reset {
            unsafe { f() }
        }
    }

    pub fn describe_raw(
        &self,
        frame: &Frame,
        options: &CString,
        language: Option<&CString>,
        keywords: Option<&CString>,
    ) -> Result<VisionResult, CoreError> {
        let mut cap = INITIAL_BUFFER;
        loop {
            let mut buf = vec![0u8; cap];
            let lang = language.map_or(std::ptr::null(), |c| c.as_ptr());
            let kw = keywords.map_or(std::ptr::null(), |c| c.as_ptr());
            let rc = unsafe {
                (self.describe)(
                    frame.rgb.as_ptr(),
                    frame.width as c_int,
                    frame.height as c_int,
                    options.as_ptr(),
                    lang,
                    kw,
                    buf.as_mut_ptr() as *mut c_char,
                    cap as c_int,
                )
            };
            if rc >= 0 {
                if buf[0] == 0 {
                    return Err(CoreError::Backend("engine returned an empty result".into()));
                }
                let s = unsafe { CStr::from_ptr(buf.as_ptr() as *const c_char) }
                    .to_str()
                    .map_err(|e| CoreError::Backend(format!("engine output is not UTF-8: {e}")))?;
                return serde_json::from_str(s).map_err(|e| {
                    CoreError::Backend(format!("engine output is not valid JSON: {e}"))
                });
            }
            let msg = self.last_error();
            if let Some(needed) = needed_bytes(&msg) {
                if needed > cap {
                    cap = needed + 16;
                    continue;
                }
            }
            return Err(CoreError::Backend(msg));
        }
    }
}

/// Parse `"...: 3699 bytes needed"` into `Some(3699)`.
fn needed_bytes(msg: &str) -> Option<usize> {
    let idx = msg.find("bytes needed")?;
    let digits: String = msg[..idx]
        .trim_end()
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    digits.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::needed_bytes;

    #[test]
    fn parses_needed_size() {
        assert_eq!(needed_bytes("output buffer is too small: 3699 bytes needed"), Some(3699));
        assert_eq!(needed_bytes("some other error"), None);
    }
}
