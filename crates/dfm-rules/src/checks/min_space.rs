//! Minimum clearance (copper-to-copper spacing) check.
//!
//! Algorithm:
//! 1. Build R-Tree index of all copper polygons on same layer
//! 2. For each polygon, query R-Tree for candidates within threshold
//! 3. Compute exact polygon-to-polygon distance for candidates
//! 4. Distance < threshold → violation

use crate::violation::Violation;
use dfm_gerber::types::PcbData;

pub fn check(_pcb: &PcbData, _min_clearance_mm: f64) -> Vec<Violation> {
    // TODO: Phase 2
    todo!()
}
