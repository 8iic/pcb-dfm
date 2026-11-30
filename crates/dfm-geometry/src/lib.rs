//! Computational geometry engine for DFM analysis.
//!
//! Provides a unified API over multiple geometry backends:
//! - i_overlay: boolean operations (union, intersection, difference)
//! - clipper2-rust: polygon offset (inflate/deflate)
//! - geo: distance, area, containment, centroid
//! - rstar: R-Tree spatial indexing

pub mod boolean;
pub mod offset;
pub mod distance;
pub mod spatial;
pub mod skeleton;
pub mod connected;
pub mod convert;

pub mod cam_rect;
