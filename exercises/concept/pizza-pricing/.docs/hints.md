# Hints

## General

- The [Boxes concept][concept-boxes] shows a type that contains values of the same type.
- The Rust book has a section about [recursive types][ref-book-recursive].

## 1. Add the extras

- A `Pizza` directly inside a `Pizza` has no fixed size, so it needs a box.
- `Box::new` puts the pizza, which is `self`, into the box.

## 2. Calculate the price of a pizza

- Match on `self`.
  The plain pizzas have a fixed price.
- For an extra, ask the pizza inside for its price, with the same method, and add something to it.

## 3. Remove the extras

- A plain pizza is the result itself.
- For an extra, look at the pizza inside, and repeat.
- The method owns `self`, so it can move the pizza out of the box.

## 4. Calculate the price of an order

- The extra cost depends only on the number of pizzas.
- Add up the prices in a loop, as the [Slices concept][concept-slices] shows.

[concept-boxes]: https://exercism.org/tracks/rust/concepts/boxes
[concept-slices]: https://exercism.org/tracks/rust/concepts/slices
[ref-book-recursive]: https://doc.rust-lang.org/book/ch15-01-box.html#enabling-recursive-types-with-boxes
