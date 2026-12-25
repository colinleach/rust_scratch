# Hints

## General

- The [Ownership concept][concept-ownership] explains when a value moves, and when it is copied.
- The Rust book has a chapter about [ownership][ref-book-ownership].
- If the compiler says "borrow of moved value" or "use of moved value", its message also shows where the value moved.

## 1. Hand in a coat

- The hook's number is needed twice.
  Numbers are `Copy`, so that is not a problem.

## 2. Collect a coat

- Take the tuple apart with a [pattern][concept-tuples], or use the position.
- The coat moves out of the entry, and then out of the function.

## 3. Swap two coats

- Take both entries apart first.
- Then build the new ones.
  Each coat moves exactly once.

## 4. Put up a notice

- `format!` only looks at the coat, and does not take it.
- Write the notice before the coat moves into the result.

## 5. Make a second coat

- A `String` is not copied by itself, but there is a [method][ref-book-clone] that makes another one.

[concept-ownership]: https://exercism.org/tracks/rust/concepts/ownership
[concept-tuples]: https://exercism.org/tracks/rust/concepts/tuples
[ref-book-clone]: https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#variables-and-data-interacting-with-clone
[ref-book-ownership]: https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html
