use std::path::{Path, PathBuf};

use vision_core::{CoreError, Frame, FrameSource, SourceInfo};

use crate::load_image_frame;

/// A folder of images, yielded in sorted name order, one per call.
pub struct FolderSource {
    name: String,
    files: Vec<PathBuf>,
    idx: usize,
}

impl FolderSource {
    pub fn open(path: &Path) -> Result<Self, CoreError> {
        if !path.is_dir() {
            return Err(CoreError::Image(format!(
                "not a directory: {}",
                path.display()
            )));
        }
        let mut files: Vec<PathBuf> = std::fs::read_dir(path)?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.is_file() && is_image(p))
            .collect();
        files.sort();
        Ok(FolderSource {
            name: path.display().to_string(),
            files,
            idx: 0,
        })
    }

    pub fn remaining(&self) -> usize {
        self.files.len().saturating_sub(self.idx)
    }
}

fn is_image(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase());
    matches!(
        ext.as_deref(),
        Some("jpg" | "jpeg" | "png" | "bmp" | "gif" | "webp" | "tif" | "tiff")
    )
}

impl FrameSource for FolderSource {
    fn info(&self) -> SourceInfo {
        SourceInfo {
            name: format!("{} ({} files)", self.name, self.files.len()),
            kind: "folder".into(),
        }
    }

    fn next_frame(&mut self) -> Result<Frame, CoreError> {
        let path = self
            .files
            .get(self.idx)
            .cloned()
            .ok_or_else(|| CoreError::Other("folder source is exhausted".into()))?;
        self.idx += 1;
        load_image_frame(&path)
    }
}
