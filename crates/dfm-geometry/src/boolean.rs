//! Boolean operations on polygons using i_overlay.

use geo::MultiPolygon;

/// Compute the union of two polygon sets.
pub fn union(a: &MultiPolygon<f64>, b: &MultiPolygon<f64>) -> MultiPolygon<f64> {
    let _ = (a, b);
    // TODO: Phase 2 — i_overlay union
    todo!()
}

/// Compute the intersection of two polygon sets.
pub fn intersection(a: &MultiPolygon<f64>, b: &MultiPolygon<f64>) -> MultiPolygon<f64> {
    let _ = (a, b);
    todo!()
}

/// Compute the difference: a minus b.
pub fn difference(a: &MultiPolygon<f64>, b: &MultiPolygon<f64>) -> MultiPolygon<f64> {
    let _ = (a, b);
    todo!()
}
