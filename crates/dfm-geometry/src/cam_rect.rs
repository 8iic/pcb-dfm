//! Bounded integer CAM polarity composition POC: axis-aligned rectangular
//! exposures only. Not a Gerber flattener or release check.
use clipper2_rust::core::{FillRule, Paths64, Point64};
use clipper2_rust::engine::ClipType;
use clipper2_rust::engine_public::Clipper64;
use thiserror::Error;

/// 1000 mm from local origin in each axis; a POC limit, not a PCB standard.
const LIMIT_NM: i64 = 1_000_000_000;
const MAX_EXPOSURES: usize = 1024;
const MAX_VERTICES: usize = 100_000;

#[derive(Debug, Error)]
pub enum RectError {
    #[error("coordinate is non-finite or outside POC range")]
    Coordinate,
    #[error("rectangle must have strictly positive dimensions")]
    Degenerate,
    #[error("POC geometry complexity limit exceeded")]
    Limit,
    #[error("clipper execution failed (code {0})")]
    Clip(i32),
}
#[derive(Debug, Clone, Copy)]
pub enum Polarity { Dark, Clear }
#[derive(Debug, Clone, Copy)]
pub struct RectExposure {
    pub min_nm: [i64; 2],
    pub max_nm: [i64; 2],
    pub polarity: Polarity,
}

/// Round only once at the geometry boundary. Reject invalid inputs.
pub fn mm_to_nm(value: f64) -> Result<i64, RectError> {
    if !value.is_finite() || value.abs() > LIMIT_NM as f64 / 1_000_000.0 {
        return Err(RectError::Coordinate);
    }
    Ok((value * 1_000_000.0).round() as i64)
}

impl RectExposure {
    fn path(self) -> Result<Paths64, RectError> {
        let [x0,y0] = self.min_nm;
        let [x1,y1] = self.max_nm;
        if [x0,y0,x1,y1].iter().any(|v| !(-LIMIT_NM..=LIMIT_NM).contains(v)) {
            return Err(RectError::Coordinate);
        }
        if x0 >= x1 || y0 >= y1 { return Err(RectError::Degenerate); }
        Ok(vec![vec![Point64::new(x0,y0),Point64::new(x1,y0),Point64::new(x1,y1),Point64::new(x0,y1)]])
    }
}

/// Apply exposures in the given order. Dark adds copper, clear subtracts it.
/// Returned closed contours retain Clipper's outer/hole winding. No flattening,
/// image-negative, arc, aperture-macro or plated-hole semantics are implied.
pub fn compose_rectangles(exposures: &[RectExposure]) -> Result<Paths64, RectError> {
    if exposures.len() > MAX_EXPOSURES { return Err(RectError::Limit); }
    let mut image = Paths64::new();
    for exposure in exposures {
        let path = exposure.path()?;
        if image.is_empty() {
            if matches!(exposure.polarity, Polarity::Dark) { image = path; }
            continue;
        }
        let mut clipper = Clipper64::new();
        clipper.add_subject(&image);
        clipper.add_clip(&path);
        let operation = match exposure.polarity {
            Polarity::Dark => ClipType::Union,
            Polarity::Clear => ClipType::Difference,
        };
        let mut result = Paths64::new();
        if !clipper.execute(operation, FillRule::NonZero, &mut result, None) || clipper.error_code() != 0 {
            return Err(RectError::Clip(clipper.error_code()));
        }
        if result.iter().map(Vec::len).sum::<usize>() > MAX_VERTICES {
            return Err(RectError::Limit);
        }
        image = result;
    }
    Ok(image)
}

/// Twice signed area in nm², for test fixtures. Holes subtract rather than
/// adding absolute contour areas. Only call with bounded POC output.
pub fn twice_signed_area_nm2(paths: &Paths64) -> i128 {
    paths.iter().map(|p| {
        p.iter().zip(p.iter().cycle().skip(1)).map(|(a,b)| {
            i128::from(a.x)*i128::from(b.y)-i128::from(a.y)*i128::from(b.x)
        }).sum::<i128>()
    }).sum()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn rect(x0:i64,y0:i64,x1:i64,y1:i64,polarity:Polarity)->RectExposure {
        RectExposure {min_nm:[x0,y0],max_nm:[x1,y1],polarity}
    }
    #[test]
    fn dark_clear_dark_keeps_hole_and_restores_island() {
        let dark = rect(0,0,100,100,Polarity::Dark);
        let clear = rect(20,20,80,80,Polarity::Clear);
        let island = rect(40,40,60,60,Polarity::Dark);
        assert_eq!(twice_signed_area_nm2(&compose_rectangles(&[dark,clear]).unwrap()).abs(),12800);
        assert_eq!(twice_signed_area_nm2(&compose_rectangles(&[dark,clear,island]).unwrap()).abs(),13600);
        assert_eq!(twice_signed_area_nm2(&compose_rectangles(&[clear,dark]).unwrap()).abs(),20000);
    }
    #[test]
    fn touching_dark_shapes_union_and_total_clear() {
        let left=rect(0,0,100,100,Polarity::Dark);
        let right=rect(100,0,200,100,Polarity::Dark);
        assert_eq!(twice_signed_area_nm2(&compose_rectangles(&[left,right]).unwrap()).abs(),40000);
        let clear=rect(-1,-1,201,101,Polarity::Clear);
        assert!(compose_rectangles(&[left,right,clear]).unwrap().is_empty());
    }
    #[test]
    fn invalid_coordinates_and_degenerate_rectangles_rejected() {
        assert_eq!(mm_to_nm(0.1).unwrap(),100_000);
        assert_eq!(mm_to_nm(-0.001).unwrap(),-1000);
        assert!(mm_to_nm(f64::NAN).is_err());
        assert!(mm_to_nm(1001.0).is_err());
        assert!(compose_rectangles(&[rect(0,0,0,10,Polarity::Dark)]).is_err());
    }
}
