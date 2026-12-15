use std::path::{Path, PathBuf};

use vision_core::{CoreError, Frame, FrameSource, SourceInfo};

use crate::load_image_frame;

/// A single image file, yielding one frame.
pub struct FileSource {
    path: PathBuf,
    done: bool,
}

impl FileSource {
    pub fn open(path: &Path) -> Result<Self, CoreError> {
        if !path.is_file() {
            return Err(CoreError::Image(format!("not a file: {}", path.display())));
        }
        Ok(FileSource {
            path: path.to_path_buf(),
            done: false,
        })
    }
}

impl FrameSource for FileSource {
    fn info(&self) -> SourceInfo {
        SourceInfo {
            name: self.path.display().to_string(),
            kind: "file".into(),
        }
    }

    fn next_frame(&mut self) -> Result<Frame, CoreError> {
        if self.done {
            return Err(CoreError::Other("file source is exhausted".into()));
        }
        self.done = true;
        load_image_frame(&self.path)
    }
}
