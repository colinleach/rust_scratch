# Hints

## General

- The [Iterators concept][concept-iterators] has tables of the most useful methods.
- The standard library has a page with [all of them][ref-std-iterator].
- Start with `iter()`, and end with a method that gives a result.

## 1. Find out if ratings are emphatic

- One [method][ref-std-all] checks whether something holds for every value.
- The closure gets a reference, so a comparison needs a `*`.

## 2. Change ratings to binary

- [`map`][ref-std-map] calls a closure on each value.
- An `if`, a `match` or a small calculation can turn a 5 into 1, and a 1 into 0.
- The type of the function's result tells `collect` what to make.

## 3. Calculate the average rating

- [`sum`][ref-std-sum] needs to know the type of its result.
- Convert both numbers before you divide them, and deal with an empty list first.

## 4. Find the emphatic customers

- [`filter`][ref-std-filter] keeps some of the values, and the function from task 1 can decide which.
- A closure can take a tuple apart in its parameter.
- Then turn each customer into a name.

## 5. Publish the ranking

- [`enumerate`][ref-std-enumerate] gives the positions, which start with 0.

## 6. Send out the cheeses

- [`zip`][ref-std-zip] pairs the values of two series, and stops when one of them ends.

[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[ref-std-all]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.all
[ref-std-enumerate]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.enumerate
[ref-std-filter]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.filter
[ref-std-iterator]: https://doc.rust-lang.org/std/iter/trait.Iterator.html
[ref-std-map]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.map
[ref-std-sum]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.sum
[ref-std-zip]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.zip
