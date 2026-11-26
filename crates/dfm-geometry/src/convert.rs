//! Type conversion between geometry backends.
//!
//! Three geometry libraries use different polygon representations:
//! - geo: f64 coordinates (geo::Polygon, geo::MultiPolygon)
//! - i_overlay: integer coordinates (for robust boolean ops)
//! - clipper2-rust: i64 coordinates (Paths64)
//!
//! This module provides zero-copy-where-possible conversion.

/// Scale factor: 1mm = 1,000,000 internal units (nanometer precision).
pub const SCALE: f64 = 1_000_000.0;

// TODO: Phase 1
// - geo::MultiPolygon <-> i_overlay format
// - geo::MultiPolygon <-> clipper2 Paths64
// - lib_gerber_edit flatten result -> geo::MultiPolygon
