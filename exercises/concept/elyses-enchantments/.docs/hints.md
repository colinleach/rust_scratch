# Hints

## General

- The [Vectors concept][concept-vectors] shows a method for nearly every task.
- The standard library has a page with [all the methods][ref-std-vec].
- A method call works on a reference to a vector in the same way as on the vector itself.

## 1. Retrieve a card from a stack

- Positions in Rust start with 0, as in the instructions, so you can use the position as it is.

## 2. Exchange a card in the stack

- An assignment can have square brackets on its left side.

## 3. Insert a card at the top of the stack

- The top of the stack is the end of the vector.
- There is a [method][ref-std-vec-push] that adds a value there.

## 4. Remove a card from the stack

- One [method][ref-std-vec-remove] both removes the card and returns it.

## 5. Remove the top card from the stack

- The method that removes the last value also returns it, in some form.
  A semicolon after the call throws this result away.

## 6. Insert a card at the bottom of the stack

- The bottom of the stack is the start of the vector.
- There is a [method][ref-std-vec-insert] that adds a value at a given position.

## 7. Check the size of the stack

- A comparison gives a `bool`.

## 8. Make a new stack

- Start with an empty vector that can change.
- A [range][concept-ranges] and a `for` loop give the numbers one by one.

## 9. Move the top card to the bottom

- You have already written functions for both steps.
- Work out the position of the top card first, in a line of its own.
- An empty stack has no top card, so test for that before anything else.

[concept-ranges]: https://exercism.org/tracks/rust/concepts/ranges
[concept-vectors]: https://exercism.org/tracks/rust/concepts/vectors
[ref-std-vec]: https://doc.rust-lang.org/std/vec/struct.Vec.html
[ref-std-vec-insert]: https://doc.rust-lang.org/std/vec/struct.Vec.html#method.insert
[ref-std-vec-push]: https://doc.rust-lang.org/std/vec/struct.Vec.html#method.push
[ref-std-vec-remove]: https://doc.rust-lang.org/std/vec/struct.Vec.html#method.remove
