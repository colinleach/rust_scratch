# Hints

## General

- The [Loops concept][concept-loops] shows how to change a variable, and how to repeat a block of code.
- The Rust book has a section about [loops][ref-book-loops].
- If the tests time out, look for a loop whose condition never becomes `false`.

## 1. Find the interest rate

- This needs no loop, only [conditions][concept-conditionals].

## 2. Update the balance after one year

- The rate is a percentage, so the interest is that many hundredths of the balance.

## 3. Calculate the balance after several years

- Use two [variables that can change][ref-book-mut]: the balance so far, and the number of years so far.
- A parameter cannot change either, unless you copy it to a new variable, which may have the same name.
- The function from task 2 does the calculation for one year.

## 4. Calculate the years before reaching the desired balance

- This time you do not know the number of rounds in advance, but you know when to stop.
- [Repeat][ref-book-while] for as long as the balance is too low, and count the rounds.

[concept-conditionals]: https://exercism.org/tracks/rust/concepts/conditionals
[concept-loops]: https://exercism.org/tracks/rust/concepts/loops
[ref-book-loops]: https://doc.rust-lang.org/book/ch03-05-control-flow.html#repetition-with-loops
[ref-book-mut]: https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html
[ref-book-while]: https://doc.rust-lang.org/book/ch03-05-control-flow.html#streamlining-conditional-loops-with-while
