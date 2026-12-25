# Hints

## General

- The [Interior Mutability concept][concept-interior-mutability] shows how `Cell` and `RefCell` work.
- If a test panics with "already borrowed", some borrow lasts longer than you think.

## 1. Open the book, and sign it

- `borrow_mut` lends you the vector, which you can then change.

## 2. Read the book

- [`get` and `set`][ref-std-cell] are the two most important methods of a `Cell`.
- A vector of strings has a method that joins them, [`join`][ref-std-join].

## 3. Agree with the last visitor

- The entries are of type `String`, so `cloned` makes the copy, and not `copied`.
- Get a copy of the last entry first, in a statement of its own.
- Only then borrow the entries again, to add it.

## 4. Sign only if the book is free

- [`try_borrow_mut`][ref-std-try-borrow-mut] returns a `Result`.
- To change something inside an `Ok`, the name in the pattern needs a `mut`.

## 5. Hire the guides

- The [Reference Counting concept][concept-reference-counting] shows how to share a value.
- The book has a method for adding an entry already.

[concept-interior-mutability]: https://exercism.org/tracks/rust/concepts/interior-mutability
[concept-reference-counting]: https://exercism.org/tracks/rust/concepts/reference-counting
[ref-std-cell]: https://doc.rust-lang.org/std/cell/struct.Cell.html
[ref-std-join]: https://doc.rust-lang.org/std/primitive.slice.html#method.join
[ref-std-try-borrow-mut]: https://doc.rust-lang.org/std/cell/struct.RefCell.html#method.try_borrow_mut
