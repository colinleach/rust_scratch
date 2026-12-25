# Hints

## General

- The [Trait Objects concept][concept-trait-objects] shows how to work with values whose types are not known.
- The Rust book has a section about [trait objects][ref-book-trait-objects].

## 1. Build the two kinds of cars

- These are ordinary implementations of a [trait][concept-traits].

## 2. Take a car for a test drive

- You do not know the fields of the car, only its methods.
- What does the car say about its distance before the drive, and what after it?

## 3. Build a car to order

- Each branch makes a value of another type, and puts it into a [box][concept-boxes].

## 4. Race

- One loop goes inside another.
- To change the cars in a slice, loop over mutable references to them.
- `cars` is a mutable reference already, so it needs no `&mut`, but a `for` loop over it uses it up.
  Either make this the outer loop, or call [`iter_mut`][ref-std-iter-mut] for new references in each round.
- A method call goes through the box by itself.

## 5. Find the leader

- Start with the first car, if there is one.
- Remember a reference to the best car so far.

[concept-boxes]: https://exercism.org/tracks/rust/concepts/boxes
[concept-trait-objects]: https://exercism.org/tracks/rust/concepts/trait-objects
[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[ref-book-trait-objects]: https://doc.rust-lang.org/book/ch18-02-trait-objects.html
[ref-std-iter-mut]: https://doc.rust-lang.org/std/primitive.slice.html#method.iter_mut
