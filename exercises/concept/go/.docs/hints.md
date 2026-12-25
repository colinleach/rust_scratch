# Hints

## General

- The [Error Propagation concept][concept-error-propagation] shows how `?` works.
- The Rust book has a section about [`?`][ref-book-question].

## 1. Read a point

- [`split_once`][ref-std-split-once] gives both parts of the text, or `None`.
- [`ok_or`][ref-std-ok-or] turns the `None` into an error, and [`map_err`][ref-std-map-err] changes the error of `parse`.
- Put a `?` after each step that may fail.

## 2. Check a point

- `()` is a value with nothing in it, so success is `Ok(())`.
- A vector has a method that looks for a value.
- `self.ko` is an `Option<Point>`, and the point is a reference.
  You can compare after `as_ref`, or look inside with `if let`.

## 3. Play a move

- Each of the first three steps is a call of an earlier function, with a `?`.
- Change the game only after all the checks.

## 4. Play several moves

- `?` also works inside a loop, and leaves the whole method.

## 5. Look at the last stone

- `last` returns an `Option`, and so does this method.
- After the `?` you have a reference to a point, and can use its field.

[concept-error-propagation]: https://exercism.org/tracks/rust/concepts/error-propagation
[ref-book-question]: https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#a-shortcut-for-propagating-errors-the--operator
[ref-std-map-err]: https://doc.rust-lang.org/std/result/enum.Result.html#method.map_err
[ref-std-ok-or]: https://doc.rust-lang.org/std/option/enum.Option.html#method.ok_or
[ref-std-split-once]: https://doc.rust-lang.org/std/primitive.str.html#method.split_once
