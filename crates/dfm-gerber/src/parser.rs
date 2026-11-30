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
    Err(ParseError::GerberError { file: dir.display().to_string(), message: "CAM polygon conversion not implemented; use probe_directory for diagnostics only".into() })
}

/// Diagnostic parsing only, not a fabrication check or a polygonized board.
/// Input must be a flat, private, immutable staging directory. Never call it on a
/// user-writable shared path. Reject unknown files rather than letting the loader
/// silently skip them. The deliberately narrow suffix allowlist is a POC boundary.
#[derive(Debug, serde::Serialize)]
pub struct ParseProbe {
    pub analysis_status: &'static str,
    pub input_files: usize,
    pub parsed_layers: usize,
    pub layer_names: Vec<String>,
}

pub(crate) fn load_verified_board(dir: &Path) -> Result<(lib_gerber_edit::board::Board, usize), ParseError> {
    use lib_gerber_edit::board::Board;
    let fail = |message: &str| ParseError::GerberError {
        file: dir.display().to_string(), message: message.into()
    };
    let root = std::fs::symlink_metadata(dir)?;
    if !root.is_dir() || root.file_type().is_symlink() {
        return Err(fail("expected a flat staging directory, not a symlink"));
    }
    let mut count = 0usize;
    let mut bytes = 0u64;
    for item in std::fs::read_dir(dir)? {
        let entry = item?;
        let ty = entry.file_type()?;
        if !ty.is_file() || ty.is_symlink() { return Err(fail("non-regular input file")); }
        let path = entry.path();
        let ext = path.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
        let inner = ext.strip_prefix("gl").and_then(|v| v.parse::<u8>().ok()).is_some_and(|n| (1..=30).contains(&n));
        if !inner && !matches!(ext.as_str(), "gbr" | "gtl" | "gbl" | "gts" | "gbs" | "gto" | "gbo" | "gtp" | "gbp" | "gm1" | "gm2" | "gvc" | "drl" | "drd") {
            return Err(fail("unrecognized file extension; explicitly stage CAM inputs only"));
        }
        let len = entry.metadata()?.len();
        if len == 0 || len > 50 * 1024 * 1024 { return Err(fail("empty or oversized CAM file")); }
        count += 1;
        bytes = bytes.checked_add(len).ok_or_else(|| fail("size overflow"))?;
        if count > 128 || bytes > 200 * 1024 * 1024 { return Err(fail("CAM input limit exceeded")); }
    }
    if count == 0 { return Err(ParseError::NoFiles(dir.display().to_string())); }
    let loaded = Board::from_folder(dir).map_err(|e| fail(&format!("upstream loader error: {e}")))?;
    if !loaded.is_ok() { return Err(fail("one or more CAM files failed upstream loading")); }
    let board = loaded.board;
    if board.layers().len() != count { return Err(fail("loaded layer count differs from input count")); }
    if board.has_undefined() { return Err(fail("undefined Gerber layer; provide explicit layer identity")); }
    let diagnostics = board.diagnostics();
    if diagnostics.iter().any(|(_, d)| !d.is_complete()) {
        return Err(fail("upstream interpretation incomplete"));
    }
    Ok((board, count))
}

pub fn probe_directory(dir: &Path) -> Result<ParseProbe, ParseError> {
    let (board, count) = load_verified_board(dir)?;
    let mut layer_names: Vec<String> = board.diagnostics().into_iter().map(|(name, _)| name).collect();
    layer_names.sort();
    Ok(ParseProbe { analysis_status: "not_run", input_files: count, parsed_layers: board.layers().len(), layer_names })
}
