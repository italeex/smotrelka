use vision_core::{CoreError, Frame, FrameSource, SourceInfo};

/// Captures a monitor as an RGB frame on every `next_frame` call.
pub struct ScreenSource {
    monitor: xcap::Monitor,
    index: usize,
}

impl ScreenSource {
    pub fn open(index: usize) -> Result<Self, CoreError> {
        let monitors = xcap::Monitor::all()
            .map_err(|e| CoreError::Image(format!("cannot list monitors: {e}")))?;
        let monitor = monitors
            .into_iter()
            .nth(index)
            .ok_or_else(|| CoreError::Image(format!("monitor {index} not found")))?;
        Ok(ScreenSource { monitor, index })
    }
}

impl FrameSource for ScreenSource {
    fn info(&self) -> SourceInfo {
        let name = self
            .monitor
            .name()
            .map(|n| format!("monitor {n}"))
            .unwrap_or_else(|_| format!("monitor {}", self.index));
        SourceInfo {
            name,
            kind: "screen".into(),
        }
    }

    fn next_frame(&mut self) -> Result<Frame, CoreError> {
        let rgba = self
            .monitor
            .capture_image()
            .map_err(|e| CoreError::Image(format!("screen capture: {e}")))?;
        let (w, h) = (rgba.width(), rgba.height());
        let mut rgb = Vec::with_capacity(w as usize * h as usize * 3);
        for p in rgba.as_raw().chunks_exact(4) {
            rgb.extend_from_slice(&p[..3]);
        }
        Frame::new(w, h, rgb)
    }
}
