//! Solder mask bridge width check.

use crate::violation::Violation;
use dfm_gerber::types::PcbData;

pub fn check(_pcb: &PcbData, _min_bridge_mm: f64) -> Vec<Violation> {
    todo!()
}
