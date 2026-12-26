// Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
use std::path::PathBuf;
use thiserror::Error;

pub type LpResult<T> = Result<T, LpError>;

#[derive(Debug, Error)]
pub enum LpError {
    #[error("File not found: {0}")]
    NotFound(PathBuf),
    #[error("Could not read {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Unsupported or unrecognized image format: {0}")]
    UnsupportedFormat(String),
    #[error("The file is damaged or incomplete: {0}")]
    Corrupt(String),
    #[error("This document uses a feature LibrePix cannot open yet: {0}")]
    UnsupportedFeature(String),
    #[error("Canvas size {width}×{height} is outside the allowed range (1–16384).")]
    InvalidCanvas { width: u32, height: u32 },
    #[error("Nothing is selected.")]
    EmptySelection,
    #[error("The active layer is locked.")]
    LayerLocked,
    #[error("The active layer cannot be painted. Rasterize it first.")]
    NotRaster,
    #[error("Save failed: {0}")]
    Save(String),
    #[error("{0}")]
    Message(String),
}

impl LpError {
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        let path = path.into();
        if source.kind() == std::io::ErrorKind::NotFound {
            LpError::NotFound(path)
        } else {
            LpError::Io { path, source }
        }
    }
}
