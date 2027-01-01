use crate::Point3;
use std::error::Error;

pub fn get_center(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> Option<(f64, f64)> {
    let m1 = -2.0 * (a.0 - b.0);
    let n1 = -2.0 * (a.1 - b.1);
    let e = b.0.powi(2) - a.0.powi(2) + b.1.powi(2) - a.1.powi(2);
    let m2 = -2.0 * (a.0 - c.0);
    let n2 = -2.0 * (a.1 - c.1);
    let f = c.0.powi(2) - a.0.powi(2) + c.1.powi(2) - a.1.powi(2);
    solve_2x2(m1, n1, e, m2, n2, f)
}

/// A·a + B·b = E, C·a + D·b = F を解き、(a, b) を返す。
/// 解が1つに決まらないときは None。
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

#[cfg(test)]
mod test {
    use super::*;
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
}
