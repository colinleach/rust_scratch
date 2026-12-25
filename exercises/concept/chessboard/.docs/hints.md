# Hints

## General

- The [Ranges concept][concept-ranges] shows the two forms of a range, and what you can do with them.
- Rust by Example has a page about [`for`][ref-example-for].

## 1. Define the rank range

- The type of the result is [`RangeInclusive`][ref-std-range-inclusive], so the range has to include its end.

## 2. Define the file range

- A single character goes between single quotes, not double ones.

## 3. Check if a square is valid

- The two functions that you have written return ranges, and a range has a method that tests whether a value is in it.
- That method needs an `&` in front of its argument.

## 4. Count the grains of rice

- Start with the grains on the first square, and double them for each square after it.
- How many times do you have to double for square 4?
  Choose the form of the range that gives this number of rounds.

## 5. Count the grains on the dark squares

- You already have a function that gives the grains on one square.
- [`step_by`][ref-std-step-by] can skip the light squares.

[concept-ranges]: https://exercism.org/tracks/rust/concepts/ranges
[ref-example-for]: https://doc.rust-lang.org/rust-by-example/flow_control/for.html
[ref-std-range-inclusive]: https://doc.rust-lang.org/std/ops/struct.RangeInclusive.html
[ref-std-step-by]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.step_by
