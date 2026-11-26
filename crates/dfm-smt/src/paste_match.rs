//! Paste-to-pad matching using spatial proximity.

use dfm_gerber::types::PcbData;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasteMatch {
    pub paste_index: usize,
    pub pad_index: usize,
    pub area_ratio: f64,
    pub center_offset_mm: f64,
    pub overflow_area_mm2: f64,
}

pub fn match_paste_to_pads(_pcb: &PcbData) -> Vec<PasteMatch> {
    // TODO: Phase 4
    // 1. Identify SMD pads (copper pads with no corresponding drill)
    // 2. For each paste opening, find nearest SMD pad via R-Tree
    // 3. Compute area ratio, center offset, overflow
    todo!()
}
