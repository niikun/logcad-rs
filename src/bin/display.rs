use logcad::{Point3, get_circle};

fn main() {
    let left = Point3::new(-3.0, 4.0, 0.0);
    let right = Point3::new(3.0, 4.0, 0.0);

    for top_y in [5.0, 5.1, 5.5] {
        let top = Point3::new(0.0, top_y, 0.0);
        match get_circle(left, top, right) {
            Ok(circle) => println!("top_y = {top_y}: {circle}"),
            Err(e) => println!("top_y = {top_y}: error: {e}"),
        }
    }
}
