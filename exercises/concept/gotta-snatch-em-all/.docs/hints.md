# Hints

## General

- The [Hash Sets concept][concept-hash-sets] shows the most useful methods.
- The standard library has a page with [all of them][ref-std-hash-set].

## 1. Start a collection

- A set can be made from an array.
- The values have to be of type `String`.

## 2. Grow the collection

- [`insert`][ref-std-hash-set-insert] already returns what you need.

## 3. Start trading

- Two conditions have to be met, one for each card.

## 4. Keep only one of each

- Put the cards into a set, and then the set into a vector.
- `collect` can make both, if it knows the type.
- The order of a set is random, so sort the vector at the end.

## 5. Count the cards they do not have

- One [method][ref-std-difference] gives the values that are in one set, but not in another.
- [Iterators][concept-iterators] have a method that counts their values.

## 6. Count all of the cards

- Start with an empty set, and add the cards of all the collections.

## 7. Find the boring cards

- A boring card is in the first collection, so it is enough to look at the cards of that one.
- Keep the cards that all the collections contain.
- In `filter`, the closure gets a reference to a reference, so `contains` needs a `*` in front of the card.
- There may be no first collection.

[concept-hash-sets]: https://exercism.org/tracks/rust/concepts/hash-sets
[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[ref-std-difference]: https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.difference
[ref-std-hash-set]: https://doc.rust-lang.org/std/collections/struct.HashSet.html
[ref-std-hash-set-insert]: https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.insert
