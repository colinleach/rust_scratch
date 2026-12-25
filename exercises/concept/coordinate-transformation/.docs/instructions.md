# Instructions

Your design company builds web pages with shapes that move, grow and shrink.
You decide to write some reusable transformations of coordinates for your team.

A point is a tuple of its x and y coordinates.
The stub gives this type the shorter name `Point`:

```rust
pub type Point = (i32, i32);
```

A *transformation* is a function or closure that takes a point and returns a point.

Some of the functions in this exercise return a closure.
Their stubs contain one already, with a `todo!` in it, since the stub would not compile without it.
The stub of `transform_all` calls `transformation` only so that this parameter is used, and not as a clue.

## 1. Translate the coordinates

To *translate* a point is to move it.

Complete the function `translate`.
It takes the distances to move in the x and the y direction, and returns a transformation that moves a point by these distances.

```rust
let move_right = translate(2, 0);
move_right((4, 8)); // => (6, 8)
```

## 2. Scale the coordinates

Complete the function `scale`.
It takes the factors for the x and the y coordinate, and returns a transformation that multiplies the coordinates of a point by these factors.

```rust
let double = scale(2, 2);
double((6, -3)); // => (12, -6)
```

## 3. Transform several points

Complete the function `transform_all`.
It takes a list of points and a transformation, and returns a vector with the transformed points.

```rust
transform_all(&[(1, 2), (3, 4)], |(x, y)| (y, x)); // => [(2, 1), (4, 3)]
transform_all(&[(1, 2), (3, 4)], translate(10, 10)); // => [(11, 12), (13, 14)]
```

## 4. Compose two transformations

Complete the function `compose`.
It takes two transformations, and returns a new one that applies the first, and then the second to its result.

```rust
let move_and_double = compose(translate(2, 0), scale(2, 2));
move_and_double((0, 1)); // => (4, 2)
```

## 5. Move a pen

A *pen* remembers where it is.

Complete the function `pen`.
It takes the point where the pen starts, and returns a closure.
This closure takes the distances to move in the x and the y direction, moves the pen from its current position, and returns the new position.

```rust
let mut draw = pen((0, 0));
draw(5, 0); // => (5, 0)
draw(0, 3); // => (5, 3)
```
