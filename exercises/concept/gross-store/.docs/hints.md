# Hints

## General

- The [Hash Maps concept][concept-hash-maps] shows the most useful methods.
- The standard library has a page with [all the methods][ref-std-hash-map].

## 1. Store the units

- A map can be made from an array of tuples, or by inserting the values one by one.
- The keys have to be of type `String`.

## 2. Look up an item

- Looking up a key gives an `Option` with a reference in it.
- The [Options concept][concept-options] shows how to use another value in place of `None`.

## 3. Add an item to the bill

- First look up the unit, and leave the function if it does not exist.
- Work out the new quantity with the function from task 2.
  [`insert`][ref-std-hash-map-insert] replaces an old value.

## 4. Remove an item from the bill

- Look up both the item and the unit, before you change anything.
- `u32` cannot be negative, so compare before you subtract.
- If the compiler says that `bill` is borrowed already, [copy][ref-std-copied] the number out of the map first.

## 5. Print the receipt

- A `for` loop over a reference to the map gives the names and the quantities.
  `bill` is a reference already, so it needs no `&`.
- The order is random, so sort the vector at the end.

[concept-hash-maps]: https://exercism.org/tracks/rust/concepts/hash-maps
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[ref-std-copied]: https://doc.rust-lang.org/std/option/enum.Option.html#method.copied
[ref-std-hash-map]: https://doc.rust-lang.org/std/collections/struct.HashMap.html
[ref-std-hash-map-insert]: https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.insert
