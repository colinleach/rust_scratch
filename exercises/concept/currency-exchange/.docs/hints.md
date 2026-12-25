# Hints

## General

- The [Numbers concept][concept-numbers] shows how to convert one type of number to another.
- The Rust book describes the [arithmetic operators][ref-book-operations].
- If the compiler says "cannot divide" or "cannot multiply", compare the types of the two sides.

## 1. Estimate the value after exchange

- You get one unit of foreign money each time that the rate fits into the budget.

## 2. Calculate the money left after an exchange

- Take one amount away from the other.

## 3. Calculate the value of the bills

- Both arguments and the result have the same type, so nothing has to be converted.

## 4. Calculate the number of bills

- The amount and the denomination have different types, and the result is an integer.
- [`as`][ref-reference-as] cuts off the fraction, which is just what is needed here.

## 5. Calculate the leftover amount

- One way is to work out the value of the whole bills first, with the functions from the earlier tasks.
- The remainder operator works on floating-point numbers too.

## 6. Calculate the value after exchange

- Work out the fee first, then the rate that you pay, and give each a name.
- Every step after that is one of the earlier functions.
- The spread is an integer, so convert it before you calculate with it.
  Dividing one integer by another would lose the fraction.

[concept-numbers]: https://exercism.org/tracks/rust/concepts/numbers
[ref-book-operations]: https://doc.rust-lang.org/book/ch03-02-data-types.html#numeric-operations
[ref-reference-as]: https://doc.rust-lang.org/reference/expressions/operator-expr.html#type-cast-expressions
