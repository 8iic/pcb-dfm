//! Acid trap / acute angle detection.
//!
//! Traces meeting at < 90° create areas where etchant is trapped,
//! potentially leaving copper residue (short circuit risk).

use crate::violation::Violation;
use dfm_gerber::types::PcbData;

pub fn check(_pcb: &PcbData, _min_angle_degrees: f64) -> Vec<Violation> {
    todo!()
}
