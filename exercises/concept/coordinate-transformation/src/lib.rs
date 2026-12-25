pub type Point = (i32, i32);

pub fn translate(dx: i32, dy: i32) -> impl Fn(Point) -> Point {
    move |point| todo!("move {point:?} by {dx} and {dy}")
}

pub fn scale(sx: i32, sy: i32) -> impl Fn(Point) -> Point {
    move |point| todo!("scale {point:?} by {sx} and {sy}")
}

pub fn transform_all(points: &[Point], transformation: impl Fn(Point) -> Point) -> Vec<Point> {
    todo!(
        "transform {points:?}, starting with {:?}",
        transformation((0, 0))
    )
}

pub fn compose(
    first: impl Fn(Point) -> Point,
    second: impl Fn(Point) -> Point,
) -> impl Fn(Point) -> Point {
    move |point| todo!("transform {:?} and {:?}", first(point), second(point))
}

pub fn pen(start: Point) -> impl FnMut(i32, i32) -> Point {
    move |dx, dy| todo!("move the pen from {start:?} by {dx} and {dy}")
}
