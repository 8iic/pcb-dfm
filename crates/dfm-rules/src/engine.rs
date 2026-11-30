//! Fail-closed orchestration scaffold. No unimplemented check is executed.
use crate::config::{ConfigError, DfmConfig};
use crate::violation::Violation;
use dfm_gerber::types::PcbData;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error("DFM analysis is not implemented; no rules were executed")]
    NotImplemented,
}

/// Never returns an empty successful list while the implementation is incomplete.
pub fn run_all_checks(_pcb: &PcbData, config: &DfmConfig) -> Result<Vec<Violation>, EngineError> {
    config.validate()?;
    Err(EngineError::NotImplemented)
}
