//! Polygon offset (inflate/deflate) using clipper2-rust.

use geo::MultiPolygon;

/// Inflate (positive) or deflate (negative) a polygon set.
///
/// Used for:
/// - Morphological opening (erosion + dilation) in short circuit detection
/// - Min trace width check (negative offset)
/// - Clearance zone generation
pub fn offset(polygons: &MultiPolygon<f64>, distance_mm: f64) -> MultiPolygon<f64> {
    let _ = (polygons, distance_mm);
    // TODO: Phase 2 — clipper2-rust InflatePaths
    todo!()
}

/// Morphological opening: erode then dilate.
/// Used to detect narrow bridges (potential shorts).
pub fn morphological_open(polygons: &MultiPolygon<f64>, radius_mm: f64) -> MultiPolygon<f64> {
    let eroded = offset(polygons, -radius_mm);
    offset(&eroded, radius_mm)
}
