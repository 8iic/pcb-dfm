//! JSON report scaffold; not a complete coverage or release report.
use dfm_rules::violation::Violation;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct DfmReport {
    pub file_name: String,
    pub board_size_mm: (f64, f64),
    pub layer_count: usize,
    pub total_violations: usize,
    pub errors: usize,
    pub warnings: usize,
    pub violations: Vec<Violation>,
}

impl DfmReport {
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}
