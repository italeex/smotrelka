//! Frame sources: files, folders, and (later) webcams, video, streams, screens.

pub mod file;
pub mod folder;
pub mod screen;
pub mod video;
pub mod webcam;

use std::path::Path;

use vision_core::{CoreError, Frame, FrameSource};

pub use file::FileSource;
pub use folder::FolderSource;
pub use screen::ScreenSource;
pub use video::VideoSource;
pub use webcam::WebcamSource;

/// Decode an image file into an RGB frame, applying EXIF orientation so boxes
/// land correctly on photos from phones and cameras.
pub fn load_image_frame(path: &Path) -> Result<Frame, CoreError> {
    let label = path.display().to_string();
    let reader = image::ImageReader::open(path)
        .map_err(|e| CoreError::Image(format!("{label}: {e}")))?;
    decode_frame(reader, &label)
}

/// Decode image bytes (e.g. a dropped file) into an RGB frame, applying EXIF
/// orientation. `label` is used in error messages.
pub fn load_image_bytes(bytes: &[u8], label: &str) -> Result<Frame, CoreError> {
    let reader = image::ImageReader::new(std::io::Cursor::new(bytes));
    decode_frame(reader, label)
}

fn decode_frame<R: std::io::BufRead + std::io::Seek>(
    reader: image::ImageReader<R>,
    label: &str,
) -> Result<Frame, CoreError> {
    use image::ImageDecoder;
    let err = |e: &dyn std::fmt::Display| CoreError::Image(format!("{label}: {e}"));
    let reader = reader.with_guessed_format().map_err(|e| err(&e))?;
    let mut decoder = reader.into_decoder().map_err(|e| err(&e))?;
    let orientation = decoder.orientation().map_err(|e| err(&e))?;
    let mut img = image::DynamicImage::from_decoder(decoder).map_err(|e| err(&e))?;
    img.apply_orientation(orientation);
    let rgb = img.to_rgb8();
    let (w, h) = (rgb.width(), rgb.height());
    Frame::new(w, h, rgb.into_raw())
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
        "webcam" | "camera" => {
            let index = value.trim().parse::<u32>().unwrap_or(0);
            Ok(Box::new(WebcamSource::open(index)?))
        }
        "video" => Ok(Box::new(VideoSource::open(value, "video")?)),
        "stream" | "url" => Ok(Box::new(VideoSource::open(value, "stream")?)),
        "screen" => {
            let index = value.trim().parse::<usize>().unwrap_or(0);
            Ok(Box::new(ScreenSource::open(index)?))
        }
        other => Err(CoreError::Config(format!(
            "unsupported source kind: {other} (have: file, folder, webcam, video, stream, screen)"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_image_bytes_decodes_png() {
        let img = image::RgbImage::from_pixel(3, 2, image::Rgb([10, 20, 30]));
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();
        let frame = load_image_bytes(bytes.get_ref(), "test.png").unwrap();
        assert_eq!((frame.width, frame.height), (3, 2));
        assert_eq!(&frame.rgb[..3], &[10, 20, 30]);
    }
}
