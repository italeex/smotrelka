use std::sync::OnceLock;

use ffmpeg_sidecar::command::FfmpegCommand;
use ffmpeg_sidecar::download::auto_download;
use ffmpeg_sidecar::event::OutputVideoFrame;
use vision_core::{CoreError, Frame, FrameSource, SourceInfo};

/// Decodes a video file or network stream through FFmpeg into RGB frames.
///
/// FFmpeg is located in PATH or beside the executable; on first use
/// `ffmpeg-sidecar` downloads a build if none is installed.
pub struct VideoSource {
    name: String,
    kind: &'static str,
    frames: Box<dyn Iterator<Item = OutputVideoFrame>>,
}

fn ensure_ffmpeg() -> Result<(), CoreError> {
    static READY: OnceLock<Result<(), String>> = OnceLock::new();
    let r = READY.get_or_init(|| auto_download().map_err(|e| e.to_string()));
    r.clone().map_err(|e| CoreError::Backend(format!("ffmpeg unavailable: {e}")))
}

impl VideoSource {
    pub fn open(input: &str, kind: &'static str) -> Result<Self, CoreError> {
        ensure_ffmpeg()?;
        let mut child = FfmpegCommand::new()
            .hide_banner()
            .arg("-i")
            .arg(input)
            .args(["-an"])
            .rawvideo()
            .spawn()
            .map_err(|e| CoreError::Backend(format!("ffmpeg spawn: {e}")))?;
        let iter = child
            .iter()
            .map_err(|e| CoreError::Backend(format!("ffmpeg decode {input}: {e}")))?;
        let frames = Box::new(iter.filter_frames());
        Ok(VideoSource {
            name: input.to_string(),
            kind,
            frames,
        })
    }
}

impl FrameSource for VideoSource {
    fn info(&self) -> SourceInfo {
        SourceInfo {
            name: self.name.clone(),
            kind: self.kind.into(),
        }
    }

    fn next_frame(&mut self) -> Result<Frame, CoreError> {
        let f = self
            .frames
            .next()
            .ok_or_else(|| CoreError::Other("video source is exhausted".into()))?;
        Frame::new(f.width, f.height, f.data)
    }
}
