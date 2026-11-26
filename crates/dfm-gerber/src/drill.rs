//! Excellon drill file parsing.

use crate::types::Drill;
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DrillError {
    #[error("Failed to read drill file: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Parse error in drill file: {0}")]
    ParseError(String),
}

/// Parse an Excellon drill file.
pub fn parse_drill_file(_path: &Path) -> Result<Vec<Drill>, DrillError> {
    // TODO: Phase 1 implementation
    // lib_gerber_edit handles Excellon within Board::from_folder
    todo!("Phase 1: Excellon parsing")
}
