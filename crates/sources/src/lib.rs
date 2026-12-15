//! Frame sources: files, folders, and (later) webcams, video, streams, screens.

pub mod file;
pub mod folder;

use std::path::Path;

use vision_core::{CoreError, Frame, FrameSource};

pub use file::FileSource;
pub use folder::FolderSource;

/// Decode an image file into an RGB frame.
pub fn load_image_frame(path: &Path) -> Result<Frame, CoreError> {
    let img = image::open(path)
        .map_err(|e| CoreError::Image(format!("{}: {e}", path.display())))?
        .to_rgb8();
    let (w, h) = (img.width(), img.height());
    Frame::new(w, h, img.into_raw())
}

/// Open a source from a `kind:value` spec, e.g. `file:photo.jpg` or
/// `folder:C:/images`.
pub fn open(spec: &str) -> Result<Box<dyn FrameSource>, CoreError> {
    let (kind, value) = spec.split_once(':').ok_or_else(|| {
        CoreError::Config(format!("source must be kind:value, got {spec:?}"))
    })?;
    match kind {
        "file" => Ok(Box::new(FileSource::open(Path::new(value))?)),
        "folder" | "dir" => Ok(Box::new(FolderSource::open(Path::new(value))?)),
        other => Err(CoreError::Config(format!(
            "unsupported source kind: {other} (have: file, folder)"
        ))),
    }
}
