# Hints

## General

- The Rust book has a chapter about [functions][ref-book-functions].
- The [Basics concept][concept-basics] shows how to write the body of a function, and how to call another function.
- If the compiler says "mismatched types", check for a [semicolon][ref-book-return] after the last line of the function.

## 1. Define the expected oven time in minutes

- The body of a function can be as short as a single [number][ref-book-return].

## 2. Calculate the remaining oven time in minutes

- [Subtract][ref-book-operators] the time already spent from the expected time.
- You can call the function from task 1, rather than writing the same number again.
- A call needs its parentheses, even when there are no arguments.

## 3. Calculate the preparation time in minutes

- Every layer takes the same time, so [multiply][ref-book-operators].
- A name made with [`let`][ref-book-variables] can say what the number 2 means, but you do not need one.

## 4. Calculate the total working time in minutes

- The total has two parts, which you [add][ref-book-operators] together.
- You already have a function that works out one of the parts.

[concept-basics]: https://exercism.org/tracks/rust/concepts/basics
[ref-book-functions]: https://doc.rust-lang.org/book/ch03-03-how-functions-work.html
[ref-book-operators]: https://doc.rust-lang.org/book/appendix-02-operators.html
[ref-book-return]: https://doc.rust-lang.org/book/ch03-03-how-functions-work.html#functions-with-return-values
[ref-book-variables]: https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html
