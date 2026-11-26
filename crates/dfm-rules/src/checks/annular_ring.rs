//! Annular ring check.
//!
//! Algorithm:
//! 1. For each drill hole, find the covering copper pad via R-Tree
//! 2. Compute ring = min_distance(drill_circle_boundary, pad_boundary)
//! 3. Ring < threshold → violation

use crate::violation::Violation;
use dfm_gerber::types::PcbData;

pub fn check(_pcb: &PcbData, _min_ring_mm: f64) -> Vec<Violation> {
    // TODO: Phase 2
    todo!()
}
