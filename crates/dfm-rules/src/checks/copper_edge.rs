//! Copper-to-board-edge distance check.
//!
//! Algorithm:
//! 1. Negative offset the outline by threshold → safe zone
//! 2. Copper outside safe zone → violation
//! Or: direct distance from each copper polygon to outline edges

use crate::violation::Violation;
use dfm_gerber::types::PcbData;

pub fn check(_pcb: &PcbData, _min_edge_clearance_mm: f64) -> Vec<Violation> {
    // TODO: Phase 2
    todo!()
}
