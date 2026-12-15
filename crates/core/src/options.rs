use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Mask encoding accepted by the engine (`mask_format`).
///
/// Verified valid values from the 4.2.2 runtime: `largest`, `merged`,
/// `polygons`, `bitmap`. There is no `rle`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum MaskFormat {
    #[default]
    Largest,
    Merged,
    Polygons,
    Bitmap,
}

/// Options passed to the engine as a JSON object.
///
/// `language` and `keywords` are *not* serialized here: the C API takes them as
/// separate arguments. They are carried on this struct for the backend's use.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DescribeOptions {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<String>,
    #[serde(default)]
    pub mask_format: MaskFormat,
    #[serde(skip)]
    pub language: Option<String>,
    #[serde(skip)]
    pub keywords: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conf: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_conf: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_objects: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_text_lines: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<Value>,
}

impl DescribeOptions {
    /// Serialize to the compact JSON the engine expects. Field order is stable.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("DescribeOptions is serializable")
    }
}
