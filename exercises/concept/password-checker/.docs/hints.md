# Hints

## General

- The [Results concept][concept-results] shows how to return a `Result`, and how to look inside one.
- The Rust book has a chapter about [`Result`][ref-book-result].

## 1. Check a password

- Go through the characters once, and remember what you have seen in some variables of type `bool`.
  The [Chars concept][concept-chars] has the methods that you need.
- `match` can test for several characters with `|`, and an arm that does nothing is written `_ => {}`.
- Then check the rules in the order of the table.
- `len` counts bytes, and not characters.

## 2. Show a message

- Patterns can be nested, as in `Err(PasswordError::TooShort)`.
- The password itself does not matter here.

## 3. Read the expiry time

- [`parse`][ref-std-parse] turns text into a number.
- Its own error has another type, so you cannot simply return it.
  Match on the result, and return an error of yours.

## 4. Use a default

- Everything is in the function from task 3 already.
- `Result` has the same method for this as [`Option`][concept-options].

[concept-chars]: https://exercism.org/tracks/rust/concepts/chars
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-results]: https://exercism.org/tracks/rust/concepts/results
[ref-book-result]: https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html
[ref-std-parse]: https://doc.rust-lang.org/std/primitive.str.html#method.parse
