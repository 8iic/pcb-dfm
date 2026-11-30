//! Local findings. A finding is not proof of complete rule coverage.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity { Error, Warning, Info }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Violation {
    pub rule_id: String,
    pub severity: Severity,
    pub message: String,
    pub layer: Option<String>,
    /// Local Gerber coordinate frame in millimetres; not a native object reference.
    pub position_mm: Option<[f64; 2]>,
}
