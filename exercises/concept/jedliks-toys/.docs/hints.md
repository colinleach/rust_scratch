# Hints

## General

- The [Methods concept][concept-methods] shows the three forms of `self`.
- The Rust book has a section about [methods][ref-book-methods].

## 1. Build a car

- A car has to remember two things that never change, and two that change when it drives.
- `{self.distance}` does not work in a format string, so put the field after the text.

## 2. Drive the car

- A method with `&mut self` can change the fields.
- Check the battery before you change anything.

## 3. Check if a car can finish a race

- How many times can the car drive with the charge that is left?
  Dividing two integers gives a whole number.
- Then how far does it get?

## 4. Create a nitro car

- `new` does most of the work.
- Call an [associated function][ref-book-associated] with `Self::` or `Car::`.

## 5. Change the battery

- The method owns the car, so it can build a new one from its fields, with the [update syntax][concept-structs].
- Or make the parameter `mut self`, and change the field.

[concept-methods]: https://exercism.org/tracks/rust/concepts/methods
[concept-structs]: https://exercism.org/tracks/rust/concepts/structs
[ref-book-associated]: https://doc.rust-lang.org/book/ch05-03-method-syntax.html#associated-functions
[ref-book-methods]: https://doc.rust-lang.org/book/ch05-03-method-syntax.html
