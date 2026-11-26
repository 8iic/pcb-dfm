//! Stencil bridge width check.
//!
//! Minimum metal between adjacent paste openings on the stencil.

use dfm_gerber::types::PcbData;
use dfm_rules::violation::Violation;

pub fn check(_pcb: &PcbData, _min_bridge_mm: f64) -> Vec<Violation> {
    // TODO: Phase 4
    todo!()
}
