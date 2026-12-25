# Hints

## General

- The [Entry API concept][concept-entry-api] shows the methods that you need.
- The standard library describes [all the methods][ref-std-entry] of an entry.
- `entry` takes the key itself, and the keys are of type `String`.

## 1. Add items to the cart

- [Update a value based on the old one][ref-book-update]: a missing item can count as a quantity of 0.
- The method returns a mutable reference, so you need a `*` to change the number.

## 2. Add the basics

- One [method][ref-std-or-insert] adds a value only if there is none.

## 3. Apply a special offer

- [`and_modify`][ref-std-and-modify] deals with an item that is in the cart, and another method with one that is not.
- In the function without a name, the parameter is a mutable reference.

## 4. Group the products by aisle

- The values of this map are vectors, which start empty.
- Give the new map a type, since the compiler cannot always work it out.
- The loop gives references, but the key of the new map is a number, so get to it with a `*`.
- [`or_default`][ref-std-or-default] returns a mutable reference to the vector, so you can call its methods.

## 5. Prepare a picking list

- First get the map of the right aisle, as in task 4.
- What you get is a mutable reference to this inner map, and it has entries of its own.
- For the quantity in the inner map, think of task 1.

[concept-entry-api]: https://exercism.org/tracks/rust/concepts/entry-api
[ref-book-update]: https://doc.rust-lang.org/book/ch08-03-hash-maps.html#updating-a-value-based-on-the-old-value
[ref-std-and-modify]: https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html#method.and_modify
[ref-std-entry]: https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html
[ref-std-or-default]: https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html#method.or_default
[ref-std-or-insert]: https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html#method.or_insert
