//! Gerber file parsing using lib_gerber_edit.
//!
//! Wraps lib_gerber_edit to load a PCB from a directory of Gerber/Excellon files.

use crate::types::PcbData;
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("Failed to read directory: {0}")]
    IoError(#[from] std::io::Error),
    #[error("No valid Gerber files found in {0}")]
    NoFiles(String),
    #[error("Parse error in {file}: {message}")]
    GerberError { file: String, message: String },
}

/// Load a PCB from a directory of Gerber/Excellon files.
pub fn load_from_directory(dir: &Path) -> Result<PcbData, ParseError> {
    if !dir.is_dir() {
        return Err(ParseError::NoFiles(dir.display().to_string()));
    }

    // TODO: Phase 1 implementation
    // 1. Use lib_gerber_edit::board::Board::from_folder(dir)
    // 2. Flatten each layer to geometry
    // 3. Convert to PcbData
    todo!("Phase 1: Gerber directory loading")
}
