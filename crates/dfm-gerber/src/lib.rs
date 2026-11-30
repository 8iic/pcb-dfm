//! Gerber RS-274X / Excellon parser and polygonizer.
//!
//! Converts standard PCB fabrication files into polygon sets for DFM analysis.

pub mod types;
pub mod parser;
pub mod flatten;
pub mod drill;
pub mod stackup;

pub mod copper_rect;
