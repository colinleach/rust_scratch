# Hints

## General

- The [Crates concept][concept-crates] shows how to use `rand`.
- Look at the examples in the [documentation of `rand`][ref-crate-rand], and check that you see version 0.10.
- If the compiler does not find a method, the trait that it belongs to is not in scope.

## 1. Generate a registry number

- [`random_range`][ref-crate-rand-rngext] takes a range, which can include its end.

## 2. Generate a stardate

- A range can consist of floating-point numbers.

## 3. Generate a rounded stardate

- Rounding a random stardate may give 42000.0, which is too large.
- How many different results are there?
  Start with a random whole number.

## 4. Generate a planet

- Use a random index, or a method that [picks a value][ref-crate-rand-indexed] from a slice.

## 5. Pick some starships

- You could copy the list, [shuffle][ref-crate-rand-slice] it, and take the first few.
- There is also a [method][ref-crate-rand-indexed] that picks several different values.

[concept-crates]: https://exercism.org/tracks/rust/concepts/crates
[ref-crate-rand]: https://docs.rs/rand/0.10/rand/
[ref-crate-rand-indexed]: https://docs.rs/rand/0.10/rand/seq/trait.IndexedRandom.html
[ref-crate-rand-rngext]: https://docs.rs/rand/0.10/rand/trait.RngExt.html
[ref-crate-rand-slice]: https://docs.rs/rand/0.10/rand/seq/trait.SliceRandom.html
