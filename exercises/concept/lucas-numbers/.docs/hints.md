# Hints

## General

- The [Implementing Iterators concept][concept-implementing-iterators] shows an endless iterator, and one that ends.
- The standard library explains how to [implement an iterator][ref-std-iter-implementing].

## 1. Generate the Lucas numbers

- To work out a new number, you need the two before it.
- `next` has to return the current number, and also prepare for the next call.
  Keep the value in a variable before you change the fields.

## 2. Get the first numbers

- Your type has all the methods of [`Iterator`][ref-std-iterator] already.
- [One of them][ref-std-take] stops after a number of values.

## 3. Get the numbers up to a limit

- [Another one][ref-std-take-while] stops at the first value that does not fit a condition.
- `filter` would never come to an end.

## 4. Halve a number

- One field is enough.
- What does the field look like when the series has ended?

[concept-implementing-iterators]: https://exercism.org/tracks/rust/concepts/implementing-iterators
[ref-std-iter-implementing]: https://doc.rust-lang.org/std/iter/index.html#implementing-iterator
[ref-std-iterator]: https://doc.rust-lang.org/std/iter/trait.Iterator.html
[ref-std-take]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.take
[ref-std-take-while]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.take_while
