use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum MderError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("path not found: {0}")]
    PathNotFound(PathBuf),
    #[error("path traversal detected: {0}")]
    PathTraversal(PathBuf),
}
