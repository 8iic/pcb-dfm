//! Polygon skeletonization (Straight Skeleton / Medial Axis).
//!
//! Used for minimum trace width detection.

use geo::Polygon;

/// Compute the straight skeleton of a polygon.
/// Returns skeleton edges as line segments with their distance to the boundary.
pub fn straight_skeleton(_polygon: &Polygon<f64>) -> Vec<SkeletonEdge> {
    // TODO: Phase 2 — geo-straight-skeleton
    todo!()
}

/// A skeleton edge with its distance to the polygon boundary.
#[derive(Debug, Clone)]
pub struct SkeletonEdge {
    pub start: (f64, f64),
    pub end: (f64, f64),
    /// Distance from this edge to the polygon boundary (= half the local width).
    pub boundary_distance: f64,
}
