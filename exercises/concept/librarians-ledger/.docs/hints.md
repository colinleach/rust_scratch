# Hints

## General

- The [Folds concept][concept-folds] shows how `fold` and `reduce` work.
- For each fold, ask: what do I start with, and what does one step do?

## 1. Work out the final balance

- The accumulator is the balance.
- After each step, make sure that the balance is not negative.
  The method `max` can do this.

## 2. Read an account number

- The accumulator is the number that the digits have made so far.
- What happens to 40 when a 7 is added at its end?

## 3. Summarize the transactions

- The accumulator is a `Summary`, which starts with zeros.
- Each transaction changes one of its two [fields][concept-structs].

## 4. List the running balance

- The accumulator is the vector with the balances so far.
- The previous balance is the last value of this vector, if there is one.
  [`last`][ref-std-last] gives an `Option` with a reference to it.
- The closure has to return the vector.
- [`scan`][ref-std-scan] is another way.

## 5. Work out the opening hours

- There is no good value to start with, so use [`reduce`][ref-std-reduce].
- `iter` gives references to the shifts, so call `copied` before `reduce`.
- The closure gets two shifts, and returns one that covers them both.
- `min` and `max` give the smaller and the larger of two numbers.

[concept-folds]: https://exercism.org/tracks/rust/concepts/folds
[concept-structs]: https://exercism.org/tracks/rust/concepts/structs
[ref-std-last]: https://doc.rust-lang.org/std/primitive.slice.html#method.last
[ref-std-reduce]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.reduce
[ref-std-scan]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.scan
