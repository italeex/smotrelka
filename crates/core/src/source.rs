use serde::{Deserialize, Serialize};

use crate::{CoreError, Frame};

/// Static description of a frame source.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceInfo {
    pub name: String,
    pub kind: String,
}

/// Anything that yields RGB frames: a file, a folder, a webcam, a video, a
/// stream, or the screen. UI and CLI depend only on this trait.
pub trait FrameSource {
    fn info(&self) -> SourceInfo;
    /// Blocking read of the next frame. Returns an error when the source is
    /// exhausted or failed.
    fn next_frame(&mut self) -> Result<Frame, CoreError>;
}
