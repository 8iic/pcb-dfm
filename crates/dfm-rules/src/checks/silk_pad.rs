//! Silk screen over pad check.
//!
//! Algorithm: boolean intersection of silk layer with solder mask openings.
//! Non-empty intersection → silk printed on exposed pad.

use crate::violation::Violation;
use dfm_gerber::types::PcbData;

pub fn check(_pcb: &PcbData, _min_clearance_mm: f64) -> Vec<Violation> {
    todo!()
}
