//! Minimum trace width check.
//!
//! Algorithm (negative offset method):
//! 1. For each copper polygon, apply negative offset of min_width/2
//! 2. Areas that disappear = trace width < min_width
//! 3. Alternatively: straight skeleton + boundary distance

use crate::violation::Violation;
use dfm_gerber::types::PcbData;

pub fn check(_pcb: &PcbData, _min_width_mm: f64) -> Vec<Violation> {
    // TODO: Phase 2
    todo!()
}
