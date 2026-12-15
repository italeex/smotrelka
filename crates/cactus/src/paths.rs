use std::path::{Path, PathBuf};

use vision_core::CoreError;

/// Platform cache directory for model and engine artifacts.
pub fn cache_dir() -> PathBuf {
    directories::ProjectDirs::from("", "", "aivision")
        .map(|d| d.cache_dir().to_path_buf())
        .unwrap_or_else(|| std::env::temp_dir().join("aivision"))
}

pub fn default_weights() -> PathBuf {
    cache_dir().join("mirage.cact")
}

pub fn default_dll() -> PathBuf {
    cache_dir().join("libcactus.dll")
}

/// Locate `libcactus.dll`: explicit env var, then the cache directory.
pub fn find_dll() -> Result<PathBuf, CoreError> {
    if let Ok(p) = std::env::var("AIVISION_DLL") {
        let p = PathBuf::from(p);
        if p.is_file() {
            return Ok(p);
        }
    }
    let cached = default_dll();
    if cached.is_file() {
        return Ok(cached);
    }
    Err(CoreError::Backend(format!(
        "libcactus.dll not found; set AIVISION_DLL or run `aivision fetch-model` (looked in {})",
        cached.display()
    )))
}

/// Ensure a weights file exists and is non-empty.
pub fn ensure_weights(path: &Path) -> Result<(), CoreError> {
    match std::fs::metadata(path) {
        Ok(m) if m.len() > 0 && m.is_file() => Ok(()),
        _ => Err(CoreError::Backend(format!(
            "weights not found: {} (expected mirage.cact; run `aivision fetch-model`)",
            path.display()
        ))),
    }
}
