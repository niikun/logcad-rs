use crate::Point3;
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FitError {
    /// The three points lie on a straight line
    Collinear,
    /// The three points have different z coordinates
    DifferentZ,
    /// The points must be at least 3
    LessPoints,
}

impl fmt::Display for FitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FitError::Collinear => write!(f, "three points lie on a straight line"),
            FitError::DifferentZ => write!(f, "the three points have different z coordinates"),
            FitError::LessPoints => write!(f, "points must be at least 3"),
        }
    }
}

impl Error for FitError {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    pub center: Point3,
    pub radius: f64,
}

impl Circle {
    /// Returns Circle with the given center and radius
    pub fn new(center: Point3, radius: f64) -> Self {
        Circle { center, radius }
    }
    /// Returns the mean squared error between the circle and the points.
    pub fn mean_squared_error(&self, points: &[Point3]) -> f64 {
        points
            .iter()
            .map(|p| (self.center.distance(p) - self.radius).powi(2))
            .sum::<f64>()
            / points.len() as f64
    }
}

impl fmt::Display for Circle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "center:{}, radius:{}", self.center, self.radius)
    }
}

/// Solves `a1*x + b1*y = e` and `a2*x + b2*y = f`.
/// Returns `None` if there is no unique solution.
fn solve_2x2(a1: f64, b1: f64, e: f64, a2: f64, b2: f64, f: f64) -> Option<(f64, f64)> {
    let det = a1 * b2 - a2 * b1;
    if det == 0.0 {
        None
    } else {
        let a = (e * b2 - f * b1) / det;
        let b = (f * a1 - e * a2) / det;
        Some((a, b))
    }
}

/// Returns the center of the circle passing through three 2D points.
pub fn get_center(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> Option<(f64, f64)> {
    let m1 = -2.0 * (a.0 - b.0);
    let n1 = -2.0 * (a.1 - b.1);
    let e = b.0.powi(2) - a.0.powi(2) + b.1.powi(2) - a.1.powi(2);
    let m2 = -2.0 * (a.0 - c.0);
    let n2 = -2.0 * (a.1 - c.1);
    let f = c.0.powi(2) - a.0.powi(2) + c.1.powi(2) - a.1.powi(2);
    solve_2x2(m1, n1, e, m2, n2, f)
}

/// Returns the circle passing through three points with the same z coordinate.
pub fn get_circle_from_three_points(a: Point3, b: Point3, c: Point3) -> Result<Circle, FitError> {
    if a.z != b.z || a.z != c.z {
        return Err(FitError::DifferentZ);
    }
    let center = get_center((a.x, a.y), (b.x, b.y), (c.x, c.y)).ok_or(FitError::Collinear)?;
    let center_point3 = Point3::new(center.0, center.1, a.z);
    let radius = a.distance(&center_point3);
    Ok(Circle::new(center_point3, radius))
}
/// Returns the circle with the smallest mean squared error
/// among all circles passing through three of the points.
pub fn get_circle(points: &[Point3]) -> Result<Circle, FitError> {
    if points.len() < 3 {
        return Err(FitError::LessPoints);
    }
    if points.iter().any(|p| p.z != points[0].z) {
        return Err(FitError::DifferentZ);
    }
    let mut min_mse = f64::INFINITY;
    let mut circle = Circle::new(Point3::new(0.0, 0.0, 0.0), 0.0);
    for i in 0..points.len() - 2 {
        for j in i + 1..points.len() - 1 {
            for k in j + 1..points.len() {
                let current = get_circle_from_three_points(points[i], points[j], points[k]);
                if let Ok(current_circle) = current {
                    let current_mse = current_circle.mean_squared_error(points);
                    if min_mse > current_mse {
                        circle = current_circle;
                        min_mse = current_mse;
                    }
                }
            }
        }
    }
    if min_mse.is_infinite() {
        return Err(FitError::Collinear);
    }
    Ok(circle)
}

/// Returns the circle fitted to the points by algebraic least squares.
pub fn fit_circle(points: &[Point3]) -> Result<Circle, FitError> {
    if points.len() < 3 {
        return Err(FitError::LessPoints);
    }
    if points.iter().any(|p| p.z != points[0].z) {
        return Err(FitError::DifferentZ);
    }
    let mut sx = 0.0;
    let mut sy = 0.0;
    points.iter().for_each(|p| {
        sx += p.x;
        sy += p.y;
    });
    let mx = sx / points.len() as f64;
    let my = sy / points.len() as f64;
    let mut suu = 0.0; // sum (u * u)
    let mut svv = 0.0; // sum (v * v)
    let mut suv = 0.0; // sum (u * v)
    let mut su = 0.0; // sum(u * (u * u + v * v))
    let mut sv = 0.0; // sum(v * (u * u + v * v))
    for point in points {
        let u = point.x - mx;
        let v = point.y - my;
        suu += u * u;
        svv += v * v;
        suv += u * v;
        su += u * (u * u + v * v);
        sv += v * (u * u + v * v);
    }
    let det = suu * svv - suv * suv;
    let size = suu + svv;
    if det < size.powi(2) * 1e-12 {
        return Err(FitError::Collinear);
    }
    let (a, b) =
        solve_2x2(2.0 * suu, 2.0 * suv, su, 2.0 * suv, 2.0 * svv, sv).ok_or(FitError::Collinear)?;
    let center = Point3::new(a + mx, b + my, points[0].z);
    let radius = (a.powi(2) + b.powi(2) + (suu + svv) / points.len() as f64).sqrt();
    Ok(Circle::new(center, radius))
}

#[cfg(test)]
mod test {
    use super::*;
    use approx::assert_abs_diff_eq;
    #[test]
    fn test_solve_2x2() {
        let a1 = 6.0;
        let b1 = 2.0;
        let e = 10.0;
        let a2 = 6.0;
        let b2 = -2.0;
        let f = 2.0;
        let ans = solve_2x2(a1, b1, e, a2, b2, f).unwrap();
        assert_eq!(ans, (1.0, 2.0));
    }
    #[test]
    fn test_get_center() {
        let a = (-2.0, 6.0);
        let b = (1.0, 7.0);
        let c = (4.0, 6.0);
        let ans = get_center(a, b, c);
        assert_eq!(ans, Some((1.0, 2.0)));
        assert_eq!(get_center((0., 0.), (1., 1.), (2., 2.)), None);
    }

    #[test]
    fn test_get_circle_from_three_points() {
        let a = Point3::new(-2.0, 6.0, 0.0);
        let b = Point3::new(1.0, 7.0, 0.0);
        let c = Point3::new(4.0, 6.0, 0.0);
        let d = Point3::new(4.0, 6.0, 0.1);
        let e = Point3::new(1.0, 6.0, 0.0);
        let circle1 = get_circle_from_three_points(a, b, c).unwrap();
        let circle2 = get_circle_from_three_points(a, b, d);
        let circle3 = get_circle_from_three_points(a, e, c);
        assert_eq!(circle1, Circle::new(Point3::new(1.0, 2.0, 0.0), 5.0));
        assert_eq!(circle2, Err(FitError::DifferentZ));
        assert_eq!(circle3, Err(FitError::Collinear));
    }
    #[test]
    fn test_mean_squared_error() {
        let circle = Circle::new(Point3::new(0., 0., 0.), 5.0);
        let points1 = [
            Point3::new(5.1, 0.0, 0.0),
            Point3::new(0.0, 4.9, 0.0),
            Point3::new(-5.1, 0.0, 0.0),
            Point3::new(0.0, -4.9, 0.0),
        ];
        let points2 = vec![
            Point3::new(4.0, 0.0, 0.0),
            Point3::new(0.0, 6.0, 0.0),
            Point3::new(-6.0, 0.0, 0.0),
            Point3::new(0.0, -4.0, 0.0),
        ];
        let points3 = vec![
            Point3::new(4.0, 3.0, 0.0),
            Point3::new(-4.0, -3.0, 0.0),
            Point3::new(3.0, 4.0, 0.0),
            Point3::new(-3.0, 4.0, 0.0),
        ];
        assert_abs_diff_eq!(circle.mean_squared_error(&points1), 0.01, epsilon = 1e-8);
        assert_abs_diff_eq!(circle.mean_squared_error(&points2), 1.00, epsilon = 1e-8);
        assert_abs_diff_eq!(circle.mean_squared_error(&points3), 0.0, epsilon = 1e-8);
    }

    #[test]
    fn test_get_circle() {
        let points1 = [
            Point3::new(5.1, 0.0, 0.0),
            Point3::new(0.0, 5.0, 0.0),
            Point3::new(-5.1, 0.0, 0.0),
            Point3::new(0.0, -4.9, 0.0),
            Point3::new(4.9, 0.0, 0.0),
            Point3::new(0.0, 5.1, 0.0),
            Point3::new(5.0, 0.0, 0.0),
            Point3::new(-4.0, 3.0, 0.0),
            Point3::new(3.0, 4.1, 0.0),
        ];
        let points2 = [Point3::new(6.1, 0.0, 0.0), Point3::new(0.0, 4.9, 0.0)];
        let line = [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(2.0, 2.0, 0.0),
        ];

        let different_z = [
            Point3::new(5.0, 0.0, 0.0),
            Point3::new(0.0, 5.0, 1.0),
            Point3::new(-5.0, 0.0, 2.0),
        ];
        let circle1 = get_circle(&points1).unwrap();
        let circle2 = get_circle(&points2);
        assert_abs_diff_eq!(circle1.center.x, 0.0, epsilon = 1e-1);
        assert_abs_diff_eq!(circle1.center.y, 0.0, epsilon = 1e-1);
        assert_abs_diff_eq!(circle1.radius, 5.0, epsilon = 1e-1);
        assert_eq!(circle2, Err(FitError::LessPoints));
        assert_eq!(get_circle(&line), Err(FitError::Collinear));
        assert_eq!(get_circle(&different_z), Err(FitError::DifferentZ));
    }

    #[test]
    fn test_fit_circle() {
        let points1 = [
            Point3::new(5.1, 0.0, 0.0),
            Point3::new(0.0, 5.0, 0.0),
            Point3::new(-5.1, 0.0, 0.0),
            Point3::new(0.0, -4.9, 0.0),
            Point3::new(4.9, 0.0, 0.0),
            Point3::new(0.0, 5.1, 0.0),
            Point3::new(5.0, 0.0, 0.0),
            Point3::new(-4.0, 3.0, 0.0),
            Point3::new(3.0, 4.1, 0.0),
        ];
        let points2 = [Point3::new(6.1, 0.0, 0.0), Point3::new(0.0, 4.9, 0.0)];
        let line = [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(2.0, 2.0, 0.0),
        ];

        let different_z = [
            Point3::new(5.0, 0.0, 0.0),
            Point3::new(0.0, 5.0, 1.0),
            Point3::new(-5.0, 0.0, 2.0),
        ];
        let circle1 = fit_circle(&points1).unwrap();
        let circle2 = fit_circle(&points2);
        assert_abs_diff_eq!(circle1.center.x, 0.0, epsilon = 1e-1);
        assert_abs_diff_eq!(circle1.center.y, 0.0, epsilon = 1e-1);
        assert_abs_diff_eq!(circle1.radius, 5.0, epsilon = 1e-1);
        assert_eq!(circle2, Err(FitError::LessPoints));
        assert_eq!(fit_circle(&line), Err(FitError::Collinear));
        assert_eq!(fit_circle(&different_z), Err(FitError::DifferentZ));
    }

    #[test]
    fn test_fit_circle_nearly_collinear() {
        // y = 0.3x + 0.1
        let line = [
            Point3::new(0.0, 0.1, 0.0),
            Point3::new(0.1, 0.13, 0.0),
            Point3::new(0.2, 0.16, 0.0),
        ];
        assert_eq!(fit_circle(&line), Err(FitError::Collinear));
    }

    #[test]
    fn test_fit_circle_small() {
        let p1 = Point3::new(0.005, 0.0, 0.0);
        let p2 = Point3::new(-0.005, 0.0, 0.0);
        let p3 = Point3::new(0.0, 0.005, 0.0);
        let p4 = Point3::new(0.0, -0.005, 0.0);
        let circle1 = fit_circle(&[p1, p2, p3, p4]).unwrap();
        assert_abs_diff_eq!(circle1.radius, 0.005, epsilon = 1e-8);
    }
}
