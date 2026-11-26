//! Hole-to-trace and hole-to-hole distance checks.

use crate::violation::Violation;
use dfm_gerber::types::PcbData;

pub fn check_hole_to_trace(_pcb: &PcbData, _min_distance_mm: f64) -> Vec<Violation> {
    todo!()
}

pub fn check_hole_to_hole(_pcb: &PcbData, _min_distance_mm: f64) -> Vec<Violation> {
    todo!()
}
