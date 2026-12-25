# Hints

## General

- The [Booleans concept][concept-booleans] shows the three operators, and the order in which they are worked out.
- The Rust book has a table of all the [operators][ref-book-operators].
- Every parameter is a `bool` already, so there is nothing to compare it with.

## 1. Check if a fast attack can be made

- The answer is the opposite of the parameter.

## 2. Check if the group can be spied upon

- One person who is awake is enough, so think about which operator needs only one `true`.
- An operator can be used several times in one expression.

## 3. Check if the prisoner can be signaled

- Two things must hold at the same time.
- "The archer is sleeping" is the opposite of a value that you have.

## 4. Check if the prisoner can be freed

- There are two separate ways to free the prisoner.
  Write an expression for each of them first, and give each one a name with `let`.
- Freeing the prisoner is possible if either way is.

[concept-booleans]: https://exercism.org/tracks/rust/concepts/booleans
[ref-book-operators]: https://doc.rust-lang.org/book/appendix-02-operators.html
