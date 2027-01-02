use std::fmt;

/// A point in 3D space. Units are millimeters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Point3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Point3 { x, y, z }
    }
    /// Returns the distance between two points.
    pub fn distance(&self, other: &Self) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2) + (self.z - other.z).powi(2))
            .sqrt()
    }
    /// Returns the midpoint of two points.
    pub fn get_midpoint(&self, other: &Self) -> Self {
        let x = (self.x + other.x) / 2.0;
        let y = (self.y + other.y) / 2.0;
        let z = (self.z + other.z) / 2.0;
        Point3::new(x, y, z)
    }
}

impl fmt::Display for Point3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({:.2}, {:.2}, {:.2})", self.x, self.y, self.z)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_point3_format() {
        let p1 = Point3::new(1., 2., 3.);
        assert_eq!(p1.to_string(), "(1.00, 2.00, 3.00)".to_string());
    }

    #[test]
    fn test_point3_distance() {
        let point_a = Point3::new(0., 0., 0.);
        let point_b = Point3::new(3., 4., 0.);
        let point_c = Point3::new(0., 4., 3.);

        let distance_1 = point_a.distance(&point_b);
        let distance_2 = point_a.distance(&point_c);
        assert_eq!(distance_1, 5.0);
        assert_eq!(distance_2, 5.0);
    }
    #[test]
    fn test_get_midpoint() {
        let p1 = Point3::new(-1., -1., -1.);
        let p2 = Point3::new(1., 1., 1.);
        let p3 = p1.get_midpoint(&p2);
        assert_eq!(p3, Point3::new(0.0, 0.0, 0.0));
    }
}
