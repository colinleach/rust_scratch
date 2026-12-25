pub type Point = (i32, i32);

pub fn translate(dx: i32, dy: i32) -> impl Fn(Point) -> Point {
    move |(x, y)| (x + dx, y + dy)
}

pub fn scale(sx: i32, sy: i32) -> impl Fn(Point) -> Point {
    move |(x, y)| (x * sx, y * sy)
}

pub fn transform_all(points: &[Point], transformation: impl Fn(Point) -> Point) -> Vec<Point> {
    let mut transformed = Vec::new();
    for point in points {
        transformed.push(transformation(*point));
    }
    transformed
}

pub fn compose(
    first: impl Fn(Point) -> Point,
    second: impl Fn(Point) -> Point,
) -> impl Fn(Point) -> Point {
    move |point| second(first(point))
}

pub fn pen(start: Point) -> impl FnMut(i32, i32) -> Point {
    let (mut x, mut y) = start;
    move |dx, dy| {
        x += dx;
        y += dy;
        (x, y)
    }
}
