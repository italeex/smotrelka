use std::ffi::CString;
use std::path::Path;
use std::sync::Mutex;

use vision_core::{Backend, CoreError, DescribeOptions, Frame, VisionResult};

use crate::ffi::Engine;

/// FFI backend to the official Cactus engine. All inference calls are
/// serialized because the shared engine is not reentrant.
pub struct CactusBackend {
    engine: Engine,
    lock: Mutex<()>,
}

impl CactusBackend {
    pub fn load(weights: &Path, dll: &Path, threads: Option<usize>) -> Result<Self, CoreError> {
        let engine = Engine::new(dll)?;
        if let Some(t) = threads {
            engine.set_threads(t);
        }
        engine.load_weights(weights)?;
        Ok(CactusBackend {
            engine,
            lock: Mutex::new(()),
        })
    }

    pub fn engine_version(&self) -> &'static str {
        "4.2.2"
    }
}

fn cstring(s: &str) -> Result<CString, CoreError> {
    CString::new(s).map_err(|e| CoreError::Backend(format!("value contains NUL: {e}")))
}

impl Backend for CactusBackend {
    fn describe(&self, frame: &Frame, opts: &DescribeOptions) -> Result<VisionResult, CoreError> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let json = cstring(&opts.to_json())?;
        let language = match opts.language.as_deref() {
            None | Some("") | Some("auto") => None,
            Some(l) => Some(cstring(l)?),
        };
        let keywords = if opts.keywords.is_empty() {
            None
        } else {
            Some(cstring(&opts.keywords.join(","))?)
        };
        self.engine
            .describe_raw(frame, &json, language.as_ref(), keywords.as_ref())
    }

    fn name(&self) -> &'static str {
        "cactus"
    }
}
