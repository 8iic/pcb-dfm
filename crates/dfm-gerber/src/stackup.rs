//! Layer stackup auto-detection.
//!
//! Identifies which Gerber file corresponds to which layer type/side
//! based on filename conventions and content analysis.

use crate::types::{BoardSide, LayerKind};
use std::path::Path;

/// Auto-detected layer assignment.
pub struct LayerAssignment {
    pub kind: LayerKind,
    pub side: BoardSide,
    pub confidence: f64,
}

/// Detect layer type from filename patterns.
///
/// Common conventions:
/// - *.GTL / *-F_Cu.gbr / *_top_copper.gbr → Top Copper
/// - *.GBL / *-B_Cu.gbr → Bottom Copper
/// - *.GTS / *-F_Mask.gbr → Top Solder Mask
/// - *.GTP / *-F_Paste.gbr → Top Paste
/// - *.GTO / *-F_SilkS.gbr → Top Silk
/// - *.GKO / *-Edge_Cuts.gbr → Outline
/// - *.DRL / *.XLN → Drill
pub fn detect_layer_type(filename: &Path) -> Option<LayerAssignment> {
    let name = filename.file_name()?.to_str()?.to_lowercase();
    // TODO: Phase 1 — filename pattern matching
    let _ = name;
    todo!("Phase 1: Layer stackup detection")
}
