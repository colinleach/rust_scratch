# Hints

## General

- The [Closures concept][concept-closures] shows how to write, pass and return closures.
- The Rust book has a chapter about [closures][ref-book-closures].

## 1. Translate the coordinates

- A parameter of a closure can be a pattern, which takes the tuple apart.
- `move` lets the closure keep the two distances after the function has ended.

## 2. Scale the coordinates

- This is the same idea, with another calculation.

## 3. Transform several points

- Call the parameter like any other function.
- Build a new [vector][concept-vectors] in a loop.
- The loop gives references to the points, and the transformation takes the point itself.

## 4. Compose two transformations

- The result of one call can be the argument of another.
- Both transformations have to move into the new closure.

## 5. Move a pen

- Define variables for the position before the closure, and make them `mut`.
- With `move`, they belong to the closure, and keep their values between the calls.

[concept-closures]: https://exercism.org/tracks/rust/concepts/closures
[concept-vectors]: https://exercism.org/tracks/rust/concepts/vectors
[ref-book-closures]: https://doc.rust-lang.org/book/ch13-01-closures.html
