# Hints

## General

- The [References concept][concept-references] shows how to read and change a borrowed value.
- The Rust book has a chapter about [references and borrowing][ref-book-references].

## 1. Read a counter

- [`*`][ref-reference-deref] stands for the value that a reference points to.

## 2. Add votes to a counter

- The left side of the assignment has to be the value, not the reference.
- An operator such as `+=` works here as well.

## 3. Count a ballot

- You can [match][concept-pattern-matching] on the text.
- The function from task 2 can do the counting.
  The parameters are mutable references already, so pass them on as they are.
- An arm that does nothing is written `_ => {}`.

## 4. Transfer votes

- There are two values to change, so think about their order.

## 5. Display a result

- `format!` finds the value behind a reference by itself.

## 6. Announce the president

- A method call finds the value behind a reference by itself, too.
- One method of `String` adds text to its end.

[concept-pattern-matching]: https://exercism.org/tracks/rust/concepts/pattern-matching
[concept-references]: https://exercism.org/tracks/rust/concepts/references
[ref-book-references]: https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html
[ref-reference-deref]: https://doc.rust-lang.org/reference/expressions/operator-expr.html#the-dereference-operator
