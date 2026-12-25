# Hints

## General

- The [Enums concept][concept-enums] shows how to define variants, and how to match on them.
- The Rust book has a chapter about [enums][ref-book-enums].

## 1. Understand the answers

- The variants are separated by commas.
- A [`match`][ref-book-match] can look at the text.
- Write the type in front of the variant: `Approval::Maybe`.

## 2. Rate an activity

- Patterns can be nested, so an arm can be for one genre only.
- The [Pattern Matching concept][concept-pattern-matching] shows patterns for ranges of numbers.
- `|` lets two variants share an arm.

## 3. Write an invitation

- A pattern can [name the data][ref-book-patterns-bind] of a variant.
- The enums derive `Debug`, so `{:?}` shows the name of a genre or a cuisine.

## 4. Make it easier

- Build a new activity where something changes.
- A name as the last pattern fits all other activities, and stands for the whole value.

[concept-enums]: https://exercism.org/tracks/rust/concepts/enums
[concept-pattern-matching]: https://exercism.org/tracks/rust/concepts/pattern-matching
[ref-book-enums]: https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html
[ref-book-match]: https://doc.rust-lang.org/book/ch06-02-match.html
[ref-book-patterns-bind]: https://doc.rust-lang.org/book/ch06-02-match.html#patterns-that-bind-to-values
