# Hints

## General

- The [Conversions concept][concept-conversions] shows an implementation of each trait.
- Rust by Example has a page about [`From` and `Into`][ref-example-from].

## 1. Convert between signed and unsigned numbers

- The number types already have these traits.
- `ok` turns a `Result` into an `Option`.

## 2. Turn an essence into an elixir

- The strength has a larger type than the potency, so convert the number before you multiply it.

## 3. Turn a number into an essence

- Check for a negative number first.
- What is left either fits, or is too large, and you have a function that finds out which.

## 4. Read a label

- [`strip_suffix`][ref-std-strip-suffix] removes the end of a string, if it is there.
- Parse the rest as an `i32`, so that a negative number gets this far.
- The [Error Propagation concept][concept-error-propagation] shows how to deal with the `Option` and the `Result`.
- The last step is the conversion from task 3.

## 5. Show an elixir

- `write!` takes the formatter `f`, and then the same arguments as `format!`.
- Its result is the result of the method.

## 6. Brew an elixir

- `parse` has to know which type you want.
- Each step uses one of the traits that you have implemented.

[concept-conversions]: https://exercism.org/tracks/rust/concepts/conversions
[concept-error-propagation]: https://exercism.org/tracks/rust/concepts/error-propagation
[ref-example-from]: https://doc.rust-lang.org/rust-by-example/conversion/from_into.html
[ref-std-strip-suffix]: https://doc.rust-lang.org/std/primitive.str.html#method.strip_suffix
