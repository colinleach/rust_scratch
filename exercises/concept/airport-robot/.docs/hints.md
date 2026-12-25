# Hints

## General

- The [Traits concept][concept-traits] shows how to implement a trait, and how to use one.
- The Rust book has a chapter about [traits][ref-book-traits].

## 1. Say hello in any language

- You do not know which type the greeter has, but you know its methods from the trait.
- A method call cannot go into the braces of `format!`, so put it after the text, or get the results first.

## 2. Speak Italian

- `self` is not needed inside these methods.

## 3. Speak Portuguese

- The block for `Italian` shows how it starts.
- Both methods without a body in the trait have to be defined.

## 4. Say goodbye

- A [default method][ref-book-default] is an ordinary method with a body.
- A type that defines the method itself does not use the default.
- `say_goodbye` need not know which of the two it gets.

## 5. Speak louder

- `self.greeter` is a type with the trait, so it has all the methods.
- A `String` has a method that changes it to upper case.

[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[ref-book-default]: https://doc.rust-lang.org/book/ch10-02-traits.html#using-default-implementations
[ref-book-traits]: https://doc.rust-lang.org/book/ch10-02-traits.html
