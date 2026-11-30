//! R-Tree spatial indexing using rstar.

use geo::Polygon;
use rstar::{RTree, RTreeObject, AABB};

/// A polygon with an ID, stored in the R-Tree.
#[derive(Debug, Clone)]
pub struct IndexedPolygon {
    pub id: usize,
    pub envelope: AABB<[f64; 2]>,
    // The actual polygon is stored separately; R-Tree only indexes envelopes.
}

impl RTreeObject for IndexedPolygon {
    type Envelope = AABB<[f64; 2]>;
    fn envelope(&self) -> Self::Envelope {
        self.envelope
    }
}

/// Build an R-Tree spatial index for a set of polygons.
pub fn build_index(polygons: &[Polygon<f64>]) -> RTree<IndexedPolygon> {
    use geo::BoundingRect;
    let items: Vec<IndexedPolygon> = polygons
        .iter()
        .enumerate()
        .filter_map(|(id, poly)| {
            let rect = poly.bounding_rect()?;
            let envelope = AABB::from_corners(
                [rect.min().x, rect.min().y],
                [rect.max().x, rect.max().y],
            );
            Some(IndexedPolygon { id, envelope })
        })
        .collect();
    RTree::bulk_load(items)
}

/// Query polygons within a distance of a point.
pub fn query_nearby(
    index: &RTree<IndexedPolygon>,
    x: f64,
    y: f64,
    radius: f64,
) -> Vec<usize> {
    let query_rect = AABB::from_corners(
        [x - radius, y - radius],
        [x + radius, y + radius],
    );
    index
        .locate_in_envelope_intersecting(query_rect)
        .map(|item| item.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo::{Coord, LineString};
    fn rectangle(x: f64, y: f64) -> Polygon<f64> {
        Polygon::new(LineString::new(vec![
            Coord {x,y}, Coord {x:x+1.0,y}, Coord {x:x+1.0,y:y+1.0},
            Coord {x,y:y+1.0}, Coord {x,y},
        ]), vec![])
    }
    #[test]
    fn queries_nearby_envelopes() {
        let index = build_index(&[rectangle(0.0,0.0),rectangle(10.0,10.0)]);
        assert_eq!(query_nearby(&index,0.5,0.5,0.1),vec![0]);
        assert!(query_nearby(&index,5.0,5.0,0.1).is_empty());
    }
}
