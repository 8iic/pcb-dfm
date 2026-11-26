//! Gerber geometry flattening — convert Gerber draw commands to polygons.
//!
//! Each Gerber operation (flash, stroke, region) is converted to a closed polygon.
//! LPD/LPC polarity is handled via boolean union/difference.

use geo::MultiPolygon;

/// Flatten a parsed Gerber layer into a MultiPolygon.
///
/// This is the core conversion step:
/// - Flash (D03) → aperture shape placed at coordinate
/// - Stroke (D01) → Minkowski sum of aperture along path
/// - Arc (G02/G03) → discretized to line segments, then stroke
/// - Region (G36/G37) → vertex sequence closed to polygon
/// - LPD/LPC → boolean union/difference
pub fn flatten_layer(_layer: &()) -> MultiPolygon<f64> {
    // TODO: Phase 1 implementation
    todo!("Phase 1: Gerber flattening")
}
