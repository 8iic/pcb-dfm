//! Orphan (dead) copper detection.
//!
//! Copper regions not connected to any pad or via.

use crate::violation::Violation;
use dfm_gerber::types::PcbData;

pub fn check(_pcb: &PcbData) -> Vec<Violation> {
    todo!()
}
