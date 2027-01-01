use std::error::Error;
use std::f64::consts::TAU;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueError {
    NalongError,
    NaroundError,
}

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValueError::NalongError => write!(f, "n_along must be at least 2."),
            ValueError::NaroundError => write!(f, "n_around must be at least 1."),
        }
    }
}

impl Error for ValueError {}

/// ３次元の点。単位はmm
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

    pub fn distance(&self, other: &Self) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2) + (self.z - other.z).powi(2))
            .sqrt()
    }
}

impl fmt::Display for Point3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({:.2}, {:.2}, {:.2})", self.x, self.y, self.z)
    }
}

/// (x, y) = (0, 0)を中心とした点群を生成する。
/// n_around: 1周の点数。
pub fn generate_circle(radius: f64, n_around: usize, z: f64) -> Result<Vec<Point3>, ValueError> {
    if n_around == 0 {
        return Err(ValueError::NaroundError);
    }
    let step = TAU / n_around as f64;
    let mut results: Vec<Point3> = Vec::new();
    for i in 0..n_around {
        let x = radius * (step * i as f64).cos();
        let y = radius * (step * i as f64).sin();
        results.push(Point3::new(x, y, z));
    }
    Ok(results)
}

/// (x, y) = (0, 0)を中心として、z = 0を底面とした円柱に沿った点群を生成する。
/// n_around: 1周の点数、n_along: 長さ方向の段数（両端を含む）
pub fn generate_cylinder(
    radius: f64,
    length: f64,
    n_around: usize,
    n_along: usize,
) -> Result<Vec<Point3>, ValueError> {
    if n_along < 2 {
        return Err(ValueError::NalongError);
    }
    let step = length / (n_along - 1) as f64;
    let mut cylinder: Vec<Point3> = Vec::new();
    for i in 0..n_along {
        let circle = generate_circle(radius, n_around, step * i as f64)?;
        cylinder.extend(circle)
    }
    Ok(cylinder)
}

#[cfg(test)]
mod test {
    use super::*;
    use approx::assert_abs_diff_eq;

    #[test]
    fn test_point3_format() {
        let p1 = Point3::new(1., 1., 1.);
        assert_eq!(p1.to_string(), "(1.00, 1.00, 1.00)".to_string());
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
    fn test_generate_circle() {
        let circle1 = generate_circle(2.0, 4, 0.0).unwrap();
        let circle2 = generate_circle(1.0, 1, 0.0).unwrap();
        let circle3 = generate_circle(100.0, 0, 0.0);
        for p in &circle1 {
            let origin = Point3::new(0.0, 0.0, 0.0);
            assert_abs_diff_eq!(p.distance(&origin), 2.0, epsilon = 1e-8);
        }
        assert_eq!(circle1.len(), 4);
        assert_abs_diff_eq!(circle1[0].x, 2.0, epsilon = 1e-8);
        assert_abs_diff_eq!(circle1[0].y, 0.0, epsilon = 1e-8);
        assert_abs_diff_eq!(circle1[0].z, 0.0, epsilon = 1e-8);
        assert_abs_diff_eq!(circle1[1].x, 0.0, epsilon = 1e-8);
        assert_abs_diff_eq!(circle1[1].y, 2.0, epsilon = 1e-8);
        assert_abs_diff_eq!(circle1[1].z, 0.0, epsilon = 1e-8);
        assert_abs_diff_eq!(circle1[2].x, -2.0, epsilon = 1e-8);
        assert_abs_diff_eq!(circle1[2].y, 0.0, epsilon = 1e-8);
        assert_abs_diff_eq!(circle1[2].z, 0.0, epsilon = 1e-8);
        assert_abs_diff_eq!(circle1[3].x, 0.0, epsilon = 1e-8);
        assert_abs_diff_eq!(circle1[3].y, -2.0, epsilon = 1e-8);
        assert_abs_diff_eq!(circle1[3].z, 0.0, epsilon = 1e-8);
        assert_abs_diff_eq!(circle2[0].x, 1.0, epsilon = 1e-8);
        assert!(circle3.is_err());
    }

    #[test]
    fn test_generate_cylinder() {
        let n_around = 4;
        let n_along = 4;
        let cyl1 = generate_cylinder(2.0, 3.0, n_around, n_along).unwrap();
        let cyl2 = generate_cylinder(1., 1., 0, 2);
        let cyl3 = generate_cylinder(1., 1., 4, 1);
        for n in 0..n_along {
            let base = n_around * n;
            let z = n as f64;
            assert_abs_diff_eq!(cyl1[base].x, 2.0, epsilon = 1e-8);
            assert_abs_diff_eq!(cyl1[base].y, 0.0, epsilon = 1e-8);
            assert_abs_diff_eq!(cyl1[base].z, z, epsilon = 1e-8);
            assert_abs_diff_eq!(cyl1[base + 1].x, 0.0, epsilon = 1e-8);
            assert_abs_diff_eq!(cyl1[base + 1].y, 2.0, epsilon = 1e-8);
            assert_abs_diff_eq!(cyl1[base + 1].z, z, epsilon = 1e-8);
            assert_abs_diff_eq!(cyl1[base + 2].x, -2.0, epsilon = 1e-8);
            assert_abs_diff_eq!(cyl1[base + 2].y, 0.0, epsilon = 1e-8);
            assert_abs_diff_eq!(cyl1[base + 2].z, z, epsilon = 1e-8);
            assert_abs_diff_eq!(cyl1[base + 3].x, 0.0, epsilon = 1e-8);
            assert_abs_diff_eq!(cyl1[base + 3].y, -2.0, epsilon = 1e-8);
            assert_abs_diff_eq!(cyl1[base + 3].z, z, epsilon = 1e-8);
        }
        assert_eq!(cyl1.len(), 16);
        assert_eq!(cyl2, Err(ValueError::NaroundError));
        assert_eq!(cyl3, Err(ValueError::NalongError));
    }
}
