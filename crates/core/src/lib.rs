//! Core types, traits and option mapping for the AI Vision framework.
//!
//! Everything here is backend-agnostic: a [`Backend`] turns a [`Frame`] plus
//! [`DescribeOptions`] into a [`VisionResult`]. The Cactus engine is one
//! implementation; a future pure-Rust/wgpu backend implements the same trait.

pub mod bbox;
pub mod options;
pub mod source;
pub mod types;

pub use bbox::Bbox;
pub use options::{DescribeOptions, MaskFormat};
pub use source::{FrameSource, SourceInfo};
pub use types::{Backend, Frame, Object, TextLine, VisionResult};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("invalid frame: expected {expected} bytes of RGB, got {got}")]
    FrameSize { expected: usize, got: usize },
    #[error("image error: {0}")]
    Image(String),
    #[error("backend error: {0}")]
    Backend(String),
    #[error("config error: {0}")]
    Config(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Other(String),
}
