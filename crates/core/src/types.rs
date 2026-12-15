use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{Bbox, CoreError, DescribeOptions};

/// A single RGB frame. `rgb` is packed 8-bit RGB, `width * height * 3` bytes.
#[derive(Debug, Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
    pub seq: u64,
}

impl Frame {
    pub fn new(width: u32, height: u32, rgb: Vec<u8>) -> Result<Self, CoreError> {
        let expected = width as usize * height as usize * 3;
        if rgb.len() != expected {
            return Err(CoreError::FrameSize {
                expected,
                got: rgb.len(),
            });
        }
        Ok(Frame {
            width,
            height,
            rgb,
            seq: 0,
        })
    }
}

/// Something the model saw in the image. Unknown fields are kept in `extra`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Object {
    #[serde(default)]
    pub id: u32,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub bbox: Option<Bbox>,
    #[serde(default)]
    pub score: f32,
    #[serde(default)]
    pub mask: Option<Value>,
    #[serde(default)]
    pub position: Option<String>,
    #[serde(default)]
    pub description: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A line of recognized text.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TextLine {
    #[serde(rename = "string", default)]
    pub text: String,
    #[serde(default)]
    pub bbox: Option<Bbox>,
    #[serde(default)]
    pub score: f32,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// The full structured result of one describe pass.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VisionResult {
    #[serde(default)]
    pub scene: Option<Value>,
    #[serde(default)]
    pub objects: Vec<Object>,
    #[serde(default)]
    pub text: Vec<TextLine>,
    #[serde(default)]
    pub relations: Vec<Value>,
    #[serde(default)]
    pub reasoning: Option<String>,
    #[serde(default)]
    pub form: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Inference backend abstraction.
pub trait Backend {
    fn describe(&self, frame: &Frame, opts: &DescribeOptions) -> Result<VisionResult, CoreError>;
    fn name(&self) -> &'static str;
}
