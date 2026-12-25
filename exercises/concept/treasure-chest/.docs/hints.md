# Hints

## General

- The [Generics concept][concept-generics] shows how generic types and functions work.
- The Rust book has a chapter about [generics][ref-book-generics].
- You know nothing about the treasure, so you can only move it or lend it.

## 1. Make a chest, and look inside

- `Self` stands for `TreasureChest<T>`.
- `peek` only borrows the chest, so it has to return a reference to the treasure.

## 2. Open a chest

- The method owns the chest, so the treasure can [move][concept-ownership] out of it.

## 3. Add another treasure

- The new chest has another type than the old one, so `Self` does not fit here.
- Move the password and the treasure out of the old chest.

## 4. Try a password

- You cannot compare treasures, but you do not have to.
- `peek` returns an [`Option`][concept-options], which can tell you whether there is something in it.

## 5. Swap two treasures

- `swap_treasures` needs a type parameter for each of the two treasures, announced after its name.
- In the type of the result, these two change places.
- Build two new chests from the parts of the old ones.
- `trade_jewel` only has to call the generic function.

[concept-generics]: https://exercism.org/tracks/rust/concepts/generics
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-ownership]: https://exercism.org/tracks/rust/concepts/ownership
[ref-book-generics]: https://doc.rust-lang.org/book/ch10-01-syntax.html
