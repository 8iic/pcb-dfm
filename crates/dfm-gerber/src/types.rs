//! Core data types for PCB representation.

use geo::MultiPolygon;
use serde::{Deserialize, Serialize};

/// Complete PCB data extracted from Gerber/Excellon files.
#[derive(Debug, Clone)]
pub struct PcbData {
    /// All layers (copper, mask, silk, paste, outline).
    pub layers: Vec<Layer>,
    /// All drill holes.
    pub drills: Vec<Drill>,
    /// Board outline polygon.
    pub outline: Option<MultiPolygon<f64>>,
    /// Board size in mm (width, height).
    pub board_size: Option<(f64, f64)>,
}

/// A single PCB layer with its polygonized geometry.
#[derive(Debug, Clone)]
pub struct Layer {
    /// Layer type.
    pub kind: LayerKind,
    /// Board side.
    pub side: BoardSide,
    /// Layer name (from filename or auto-detected).
    pub name: String,
    /// Polygonized geometry for this layer.
    pub polygons: MultiPolygon<f64>,
}

/// Type of PCB layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayerKind {
    Copper,
    SolderMask,
    Paste,
    Silk,
    Outline,
}

/// Which side of the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoardSide {
    Top,
    Bottom,
    Inner(u8),
    Both,
}

/// A single drill hole.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Drill {
    /// X coordinate in mm.
    pub x: f64,
    /// Y coordinate in mm.
    pub y: f64,
    /// Hole diameter in mm.
    pub diameter: f64,
    /// Whether the hole is plated (PTH vs NPTH).
    pub plated: bool,
}
