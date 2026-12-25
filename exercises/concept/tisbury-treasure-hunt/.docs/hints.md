# Hints

## General

- The [Tuples concept][concept-tuples] shows how to make tuples, and how to take them apart.
- The Rust book has a section about [tuples][ref-book-tuples].
- `{:?}` in the `todo!` lines shows a whole tuple.
  You do not need it in your solution.

## 1. Extract a coordinate

- Get the value by its position, or with a pattern.
- The value is a `&str`, and the result a `String`: the [Strings concept][concept-strings] shows how to convert it.

## 2. Convert a coordinate

- A coordinate has two characters, so take two parts of the string, with a range for each.
- Put the two parts in parentheses, with a comma between them.

## 3. Compare two entries

- Convert the coordinate of one entry to the format of the other.
- `==` works on whole tuples.

## 4. Combine two entries

- Check first whether the entries belong together, with the function from task 3.
- [Destructuring][ref-book-destructuring] gives names to the parts that you need.
- `String::new()` or `"".to_string()` makes an empty `String`.

## 5. Follow a clue

- The argument is a tuple already, so you can match on it.
- A pattern can have a number in one place, and `_` in the other.
- Think about the order of the arms.

[concept-strings]: https://exercism.org/tracks/rust/concepts/strings
[concept-tuples]: https://exercism.org/tracks/rust/concepts/tuples
[ref-book-destructuring]: https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html#destructuring-to-break-apart-values
[ref-book-tuples]: https://doc.rust-lang.org/book/ch03-02-data-types.html#the-tuple-type
