# Hints

## General

- The [Conditionals concept][concept-conditionals] shows how to compare numbers, and how to choose between several values.
- The Rust book has a section about [`if`][ref-book-if].

## 1. Calculate the success rate

- There are five rows in the table, so there are five cases.
- Try the cases in order of speed.
  Then each condition needs only one comparison.
- Every block has to give an `f64`, so write a decimal point in each number.

## 2. Calculate the production rate per hour

- First work out how many cars are produced in all.
- The speed is an integer, and the success rate is not, so one of them has to be [converted][ref-reference-as].

## 3. Calculate the number of working items per minute

- An hour has 60 minutes.
- Converting to an integer cuts off the fraction, as the [Numbers concept][concept-numbers] explains.

[concept-conditionals]: https://exercism.org/tracks/rust/concepts/conditionals
[concept-numbers]: https://exercism.org/tracks/rust/concepts/numbers
[ref-book-if]: https://doc.rust-lang.org/book/ch03-05-control-flow.html#if-expressions
[ref-reference-as]: https://doc.rust-lang.org/reference/expressions/operator-expr.html#type-cast-expressions
