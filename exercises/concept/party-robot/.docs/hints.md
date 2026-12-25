# Hints

## General

- The [String Formatting concept][concept-string-formatting] has a table of the formats that you need.
- The standard library describes [every format][ref-std-fmt] in detail.

## 1. Welcome a new guest to the party

- The name of a parameter can go straight into the text, in braces.

## 2. Welcome a guest whose birthday is today

- Numbers go into the text in the same way as strings.

## 3. Show a line of the guest list

- Both values have a [width][ref-std-fmt-width], and an [alignment][ref-std-fmt-fill].

## 4. Give directions

- The first line is the result of the function from task 1.
- A line break in a string is written `\n`.
- The number of digits after the decimal point is called the [precision][ref-std-fmt-precision].
- You can make each line first, and then put the lines together.

[concept-string-formatting]: https://exercism.org/tracks/rust/concepts/string-formatting
[ref-std-fmt]: https://doc.rust-lang.org/std/fmt/index.html
[ref-std-fmt-fill]: https://doc.rust-lang.org/std/fmt/index.html#fillalignment
[ref-std-fmt-precision]: https://doc.rust-lang.org/std/fmt/index.html#precision
[ref-std-fmt-width]: https://doc.rust-lang.org/std/fmt/index.html#width
