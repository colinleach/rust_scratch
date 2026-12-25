# Hints

## General

- The [Ordering concept][concept-ordering] shows how to compare values, and how to sort by your own rules.
- `cmp` takes a reference to the other value.

## 1. Compare the power

- Compare the fields, and not the cards.

## 2. Sort the cards by monster

- [`sort_by`][ref-std-sort-by] takes a closure that compares two cards.

## 3. Put the coolest cards first

- `false` is less than `true`, but the shiny cards should come first.
  Which of the two cards has to be on the left side of the comparison?
- [`then_with`][ref-std-then-with] adds a second rule.

## 4. Place your bets

- The first rule is the function from task 1.
- Match on the resulting `Ordering`.
- The name belongs to the card, so return a copy of it.

## 5. Find the rarest card

- The [derived order][ref-std-ord-derive] of an enum is the one in which the variants are written.
- The compiler tells you if a trait needs another one.
- [Iterators][concept-iterators] have a method that finds the largest value.
  Call `copied` before it, to get the value itself and not a reference to it.

## 6. Sort the prices

- `f64` has a method for comparing [all possible values][ref-std-total-cmp].

[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[concept-ordering]: https://exercism.org/tracks/rust/concepts/ordering
[ref-std-ord-derive]: https://doc.rust-lang.org/std/cmp/trait.Ord.html#derivable
[ref-std-sort-by]: https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by
[ref-std-then-with]: https://doc.rust-lang.org/std/cmp/enum.Ordering.html#method.then_with
[ref-std-total-cmp]: https://doc.rust-lang.org/std/primitive.f64.html#method.total_cmp
