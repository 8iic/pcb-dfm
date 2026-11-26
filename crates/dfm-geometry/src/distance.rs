//! Distance computation between geometric objects.

use geo::{MultiPolygon, Polygon, Point};

/// Minimum distance between two polygons (edge to edge).
pub fn polygon_distance(a: &Polygon<f64>, b: &Polygon<f64>) -> f64 {
    use geo::EuclideanDistance;
    a.euclidean_distance(b)
}

/// Minimum distance from a point to a polygon boundary.
pub fn point_to_polygon_distance(point: &Point<f64>, polygon: &Polygon<f64>) -> f64 {
    use geo::EuclideanDistance;
    point.euclidean_distance(polygon)
}

/// Check if a point is inside a polygon.
pub fn point_in_polygon(point: &Point<f64>, polygon: &Polygon<f64>) -> bool {
    use geo::Contains;
    polygon.contains(point)
}

/// Minimum distance from a point to a MultiPolygon.
pub fn point_to_multi_polygon_distance(point: &Point<f64>, mp: &MultiPolygon<f64>) -> f64 {
    use geo::EuclideanDistance;
    point.euclidean_distance(mp)
}
