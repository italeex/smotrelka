use std::path::{Path, PathBuf};

use serde::Deserialize;
use vision_core::CoreError;

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Config {
    pub backend: BackendCfg,
    pub inference: InferenceCfg,
    pub ui: UiCfg,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct BackendCfg {
    pub kind: String,
    pub dll: String,
    pub weights: String,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct InferenceCfg {
    pub language: Option<String>,
    pub sections: Vec<String>,
    pub fields: Vec<String>,
    pub mask_format: String,
    pub conf: f32,
    pub text_conf: f32,
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct UiCfg {
    pub overlay_masks: bool,
    pub max_fps: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            backend: BackendCfg::default(),
            inference: InferenceCfg::default(),
            ui: UiCfg::default(),
        }
    }
}

impl Default for BackendCfg {
    fn default() -> Self {
        Self {
            kind: "cactus".into(),
            dll: String::new(),
            weights: String::new(),
        }
    }
}

impl Default for InferenceCfg {
    fn default() -> Self {
        Self {
            language: None,
            sections: vec![
                "scene".into(),
                "objects".into(),
                "text".into(),
                "relations".into(),
                "reasoning".into(),
            ],
            fields: vec!["bbox".into(), "score".into(), "mask".into()],
            mask_format: "polygons".into(),
            conf: 0.5,
            text_conf: 0.5,
        }
    }
}

impl Default for UiCfg {
    fn default() -> Self {
        Self {
            overlay_masks: true,
            max_fps: 1.0,
        }
    }
}

impl Config {
    /// Load config from an explicit path, `AIVISION_CONFIG`, or defaults.
    pub fn load(path: Option<&Path>) -> Result<Config, CoreError> {
        let path: Option<PathBuf> = match path {
            Some(p) => Some(p.to_path_buf()),
            None => std::env::var("AIVISION_CONFIG").ok().map(PathBuf::from),
        };
        let Some(path) = path else {
            return Ok(Config::default());
        };
        if !path.exists() {
            return Ok(Config::default());
        }
        let text = std::fs::read_to_string(&path)?;
        toml::from_str(&text).map_err(|e| CoreError::Config(format!("{}: {e}", path.display())))
    }
}
