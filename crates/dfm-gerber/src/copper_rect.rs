//! Restricted real-Gerber copper polygonization. Never a DFM pass report.
use crate::parser::{load_verified_board, ParseError};
use dfm_geometry::cam_rect::{compose_rectangles, mm_to_nm, twice_signed_area_nm2, Polarity, RectExposure};
use lib_gerber_edit::{flatten::{Polarity as GerberPolarity, Shape}, layer::LayerData};
use serde::Serialize;
use std::{collections::BTreeSet, path::Path};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CopperError {
    #[error(transparent)]
    Parse(#[from] ParseError),
    #[error(transparent)]
    Geometry(#[from] dfm_geometry::cam_rect::RectError),
    #[error("unsupported or invalid copper geometry: {0}")]
    Unsupported(String),
}
#[derive(Debug, Serialize)]
pub struct CopperLayer {
    pub layer_name: String,
    pub exposures: usize,
    /// Closed contours (implicit closing edge), with signed outer/hole winding.
    pub contours_nm: Vec<Vec<[i64; 2]>>,
    /// Exact twice-area of the integer polygon image, in nm²; decimal string.
    pub twice_area_nm2: String,
}
#[derive(Debug, Serialize)]
pub struct CopperProbe {
    pub analysis_status: &'static str,
    pub scope: &'static str,
    pub layers: Vec<CopperLayer>,
}

pub fn polygonize_rect_copper(dir: &Path) -> Result<CopperProbe, CopperError> {
    let (board, _) = load_verified_board(dir)?;
    let mut layers = Vec::new();
    for layer in board.layers() {
        // Restrict the POC to conventional explicit copper file extensions.
        let ext = Path::new(&layer.name).extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
        let inner = ext.strip_prefix("gl").and_then(|v|v.parse::<u8>().ok()).is_some_and(|n|(1..=30).contains(&n));
        if !inner && !matches!(ext.as_str(), "gtl" | "gbl") {
            return Err(CopperError::Unsupported(format!("non-copper or ambiguous input: {}",layer.name)));
        }
        let LayerData::Gerber(gerber) = &layer.data else {
            return Err(CopperError::Unsupported("expected Gerber data".into()));
        };
        let flat = gerber.flatten().map_err(|e| CopperError::Unsupported(e.to_string()))?;
        if flat.negative || !flat.issues.is_empty() {
            return Err(CopperError::Unsupported("negative image or incomplete flatten".into()));
        }
        let mut exposures = Vec::new();
        for expanded in flat.iter_expanded() {
            if exposures.len() >= 1024 {
                return Err(CopperError::Unsupported("exposure limit".into()));
            }
            if expanded.object.shape != Shape::Flash {
                return Err(CopperError::Unsupported("only flash objects supported".into()));
            }
            let aperture = expanded.object.aperture.and_then(|id|flat.apertures.get(&id))
                .ok_or_else(|| CopperError::Unsupported("missing aperture".into()))?;
            // Do not collapse a shape with holes, multiple contours or curves to a bounding box.
            if aperture.shapes.len()!=1 || aperture.shapes[0].len()!=1 {
                return Err(CopperError::Unsupported("multi-contour or holed aperture".into()));
            }
            let ring = &aperture.shapes[0][0];
            let mut pts = Vec::new();
            for p in ring {
                let [x,y] = expanded.transform.apply(*p);
                pts.push([mm_to_nm(x)?,mm_to_nm(y)?]);
            }
            if pts.len()>1 && pts.first()==pts.last() {pts.pop();}
            if pts.len()!=4 {
                return Err(CopperError::Unsupported("not a four-corner rectangle".into()));
            }
            let min_x=pts.iter().map(|p|p[0]).min().unwrap();
            let max_x=pts.iter().map(|p|p[0]).max().unwrap();
            let min_y=pts.iter().map(|p|p[1]).min().unwrap();
            let max_y=pts.iter().map(|p|p[1]).max().unwrap();
            let corners:BTreeSet<_> = [[min_x,min_y],[min_x,max_y],[max_x,min_y],[max_x,max_y]].into_iter().collect();
            if corners.len()!=4 || pts.iter().copied().collect::<BTreeSet<_>>()!=corners
                || pts.iter().zip(pts.iter().cycle().skip(1)).any(|(a,b)|(a[0]==b[0])==(a[1]==b[1])) {
                return Err(CopperError::Unsupported("not an axis-aligned simple rectangle after nm rounding".into()));
            }
            exposures.push(RectExposure {min_nm:[min_x,min_y],max_nm:[max_x,max_y],polarity:match expanded.polarity {
                GerberPolarity::Dark=>Polarity::Dark, GerberPolarity::Clear=>Polarity::Clear
            }});
        }
        if exposures.is_empty(){return Err(CopperError::Unsupported("empty layer".into()));}
        let image = compose_rectangles(&exposures)?;
        let area = twice_signed_area_nm2(&image).abs();
        let contours_nm=image.iter().map(|p|p.iter().map(|v|[v.x,v.y]).collect()).collect();
        layers.push(CopperLayer{layer_name:layer.name.clone(),exposures:exposures.len(),contours_nm,twice_area_nm2:area.to_string()});
    }
    if layers.is_empty(){return Err(CopperError::Unsupported("no supported copper layers".into()));}
    layers.sort_by(|a,b|a.layer_name.cmp(&b.layer_name));
    Ok(CopperProbe{analysis_status:"not_run",scope:"rectangular_flash_copper_only",layers})
}
