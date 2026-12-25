# Hints

## General

- The [Options concept][concept-options] shows several ways to look inside an `Option`.
- The standard library describes [all the methods][ref-std-option] of `Option`.

## 1. Find the number of slices

- There is a [method][ref-std-unwrap-or] that gives the value, or another one if it is missing.

## 2. Calculate the size of a slice

- Get both values first, and leave the function if one is missing.
  `let ... else` also works with a [tuple][concept-tuples] of two options.
- Then check that the values make sense.
- The number of slices is an integer, and has to be converted.

## 3. Describe a slice

- There are two cases, and each gives a text.
- The [String Formatting concept][concept-string-formatting] shows how to set the number of digits.

## 4. Find the bigger slice

- Match on a tuple of the two options.
- Where there are two values, a guard can compare them.

## 5. Find the coupon code

- [`find`][ref-std-find] returns the position of a character in a string, as an `Option`.
- The code starts one position after the `#`, and may be empty.
- The [Strings concept][concept-strings] shows how to get a part of a string.

[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-string-formatting]: https://exercism.org/tracks/rust/concepts/string-formatting
[concept-strings]: https://exercism.org/tracks/rust/concepts/strings
[concept-tuples]: https://exercism.org/tracks/rust/concepts/tuples
[ref-std-find]: https://doc.rust-lang.org/std/primitive.str.html#method.find
[ref-std-option]: https://doc.rust-lang.org/std/option/enum.Option.html
[ref-std-unwrap-or]: https://doc.rust-lang.org/std/option/enum.Option.html#method.unwrap_or
