//! Strict parsing of draft process profiles. Parsing is not factory approval.
use serde::Deserialize;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("cannot read profile: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid TOML profile: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("invalid profile value: {0}")]
    Invalid(&'static str),
}

macro_rules! section {
    ($name:ident { $($field:ident: $ty:ty),+ $(,)? }) => {
        #[derive(Debug, Clone, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct $name { $(pub $field: $ty),+ }
    };
}
section!(Info { name: String, description: String });
section!(Trace { min_width_mm: f64, min_width_inner_mm: f64 });
section!(Clearance { min_copper_mm: f64, min_copper_edge_mm: f64, min_silk_pad_mm: f64 });
section!(Drill { min_hole_mm: f64, min_annular_ring_mm: f64, min_hole_to_hole_mm: f64, min_hole_to_trace_mm: f64 });
section!(SolderMask { min_bridge_mm: f64, min_opening_mm: f64 });
section!(Paste { min_stencil_bridge_mm: f64, area_ratio_min: f64, area_ratio_max: f64, max_offset_mm: f64 });
section!(OpenShort { erosion_radius_mm: f64, min_neck_ratio: f64 });
section!(DfmConfig { info: Info, trace: Trace, clearance: Clearance, drill: Drill, solder_mask: SolderMask, paste: Paste, open_short: OpenShort });

impl DfmConfig {
    pub fn from_file(path: &Path) -> Result<Self, ConfigError> {
        Self::parse(&std::fs::read_to_string(path)?)
    }
    pub fn parse(input: &str) -> Result<Self, ConfigError> {
        let profile: Self = toml::from_str(input)?;
        profile.validate()?;
        Ok(profile)
    }
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.info.name.trim().is_empty() || self.info.description.trim().is_empty() {
            return Err(ConfigError::Invalid("info"));
        }
        let positive = [
            ("trace.min_width_mm", self.trace.min_width_mm),
            ("trace.min_width_inner_mm", self.trace.min_width_inner_mm),
            ("clearance.min_copper_mm", self.clearance.min_copper_mm),
            ("clearance.min_copper_edge_mm", self.clearance.min_copper_edge_mm),
            ("drill.min_hole_mm", self.drill.min_hole_mm),
            ("drill.min_annular_ring_mm", self.drill.min_annular_ring_mm),
            ("drill.min_hole_to_hole_mm", self.drill.min_hole_to_hole_mm),
            ("drill.min_hole_to_trace_mm", self.drill.min_hole_to_trace_mm),
            ("solder_mask.min_bridge_mm", self.solder_mask.min_bridge_mm),
            ("solder_mask.min_opening_mm", self.solder_mask.min_opening_mm),
            ("paste.min_stencil_bridge_mm", self.paste.min_stencil_bridge_mm),
            ("paste.area_ratio_min", self.paste.area_ratio_min),
            ("paste.area_ratio_max", self.paste.area_ratio_max),
            ("open_short.erosion_radius_mm", self.open_short.erosion_radius_mm),
        ];
        for (key, value) in positive {
            if !value.is_finite() || value <= 0.0 { return Err(ConfigError::Invalid(key)); }
        }
        for (key, value) in [
            ("clearance.min_silk_pad_mm", self.clearance.min_silk_pad_mm),
            ("paste.max_offset_mm", self.paste.max_offset_mm),
        ] {
            if !value.is_finite() || value < 0.0 { return Err(ConfigError::Invalid(key)); }
        }
        if self.paste.area_ratio_min > self.paste.area_ratio_max {
            return Err(ConfigError::Invalid("paste.area_ratio range"));
        }
        if !(0.0 < self.open_short.min_neck_ratio && self.open_short.min_neck_ratio <= 1.0) {
            return Err(ConfigError::Invalid("open_short.min_neck_ratio"));
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const DEFAULT: &str = include_str!("../../../rules/default.toml");
    const JLCPCB: &str = include_str!("../../../rules/jlcpcb.toml");
    #[test] fn existing_profiles_parse() { DfmConfig::parse(DEFAULT).unwrap(); DfmConfig::parse(JLCPCB).unwrap(); }
    #[test] fn invalid_thresholds_rejected() {
        assert!(DfmConfig::parse(&DEFAULT.replace("min_width_mm = 0.1", "min_width_mm = -0.1")).is_err());
        assert!(DfmConfig::parse(&DEFAULT.replace("min_width_mm = 0.1", "min_width_mm = nan")).is_err());
        assert!(DfmConfig::parse(&DEFAULT.replace("min_width_mm = 0.1", "typo_width_mm = 0.1")).is_err());
    }
}
