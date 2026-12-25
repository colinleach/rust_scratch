# Hints

## General

- The [Pattern Matching concept][concept-pattern-matching] shows the patterns that you need.
- The Rust book has a chapter about [`match`][ref-book-match].

## 1. Calculate the value of a card

- Four of the cards have the same value, and can share an arm.
- One pattern fits every card that is not in the table.

## 2. Name a hand

- A pattern can be a [range of numbers][ref-book-ranges].
- The compiler does not know that the total is at most 22, so one arm has to fit everything that is left.

## 3. Decide what to do in the first turn

- Work out the value of the dealer's card first, and the name of your hand.
- Match on the name of the hand.
  Where the option also depends on the dealer's card, add a [guard][ref-book-guards].
- Several rows of the table have the same option.

[concept-pattern-matching]: https://exercism.org/tracks/rust/concepts/pattern-matching
[ref-book-guards]: https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html#adding-conditionals-with-match-guards
[ref-book-match]: https://doc.rust-lang.org/book/ch06-02-match.html
[ref-book-ranges]: https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html#matching-ranges-of-values-with-
