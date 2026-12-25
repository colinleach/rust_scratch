# Hints

## General

- The [Chars concept][concept-chars] shows how to test characters, and how to go through a string.
- The standard library has a page with [all the methods][ref-std-char] of `char`.

## 1. Find unwanted characters

- There are two methods that together cover all the unwanted characters.

## 2. Transform a character

- The rows of the table can become the arms of a [`match`][concept-pattern-matching].
- A pattern can be a range of characters, and a guard can call a method.
- [`to_lowercase`][ref-std-char-lowercase] does not give a `char`, but `format!` accepts its result.

## 3. Clean a name

- Start with an empty `String`, and go through the characters in a loop.
- `push` adds a `char`, and `push_str` adds text.
  Which one fits the result of `transform`?
- `push_str` takes a `&str`, so a `String` needs an `&` in front.

## 4. Check the length of a name

- `len` counts bytes, and not characters.

## 5. Calculate a checksum

- `as` gives the code of a character.

[concept-chars]: https://exercism.org/tracks/rust/concepts/chars
[concept-pattern-matching]: https://exercism.org/tracks/rust/concepts/pattern-matching
[ref-std-char]: https://doc.rust-lang.org/std/primitive.char.html
[ref-std-char-lowercase]: https://doc.rust-lang.org/std/primitive.char.html#method.to_lowercase
