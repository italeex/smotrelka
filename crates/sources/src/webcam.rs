use nokhwa::{
    pixel_format::RgbFormat,
    utils::{CameraIndex, RequestedFormat, RequestedFormatType},
    Camera,
};
use vision_core::{CoreError, Frame, FrameSource, SourceInfo};

/// A local webcam, captured through the OS API (MediaFoundation on Windows).
///
/// Opening the camera happens in [`WebcamSource::open`]; each `next_frame`
/// blocks until the next frame is available.
pub struct WebcamSource {
    camera: Camera,
    index: u32,
}

impl WebcamSource {
    pub fn open(index: u32) -> Result<Self, CoreError> {
        let format =
            RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestFrameRate);
        let mut camera = Camera::new(CameraIndex::Index(index), format)
            .map_err(|e| CoreError::Image(format!("cannot open webcam {index}: {e}")))?;
        camera
            .open_stream()
            .map_err(|e| CoreError::Image(format!("cannot start webcam {index}: {e}")))?;
        Ok(WebcamSource { camera, index })
    }
}

impl FrameSource for WebcamSource {
    fn info(&self) -> SourceInfo {
        SourceInfo {
            name: format!("webcam {}", self.index),
            kind: "webcam".into(),
        }
    }

    fn next_frame(&mut self) -> Result<Frame, CoreError> {
        let buffer = self
            .camera
            .frame()
            .map_err(|e| CoreError::Image(format!("webcam frame: {e}")))?;
        let image = buffer
            .decode_image::<RgbFormat>()
            .map_err(|e| CoreError::Image(format!("webcam decode: {e}")))?;
        let (w, h) = (image.width(), image.height());
        Frame::new(w, h, image.into_raw())
    }
}
