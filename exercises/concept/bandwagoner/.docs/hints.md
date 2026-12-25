# Hints

## General

- The [Structs concept][concept-structs] shows how to define a struct, and how to work with its fields.
- The Rust book has a chapter about [structs][ref-book-structs].

## 1. Create the stats of a team

- `Coach` and `Team` show what a definition looks like.
- The parameters have the same names as the fields, which makes creating the value shorter.

## 2. Count the games

- A dot and the name give a field, also through a reference.

## 3. Create a team

- The name is a `&str`, but the field is a `String`.
- The coach and the stats can move into the team.

## 4. Replace the coach

- `..` takes the [remaining fields][ref-book-update] from another value.

## 5. Check for the same team

- `Team` derives `PartialEq`, so there is no need to compare each field.

## 6. Record a win

- The number of wins is a field of a field.
- A field can be changed through a mutable reference, without a `*`.

## 7. Check if you should root for a team

- Write one [comparison][concept-conditionals] for each line of the list, and combine them.
- A `String` can be compared with a text between quotes.

[concept-conditionals]: https://exercism.org/tracks/rust/concepts/conditionals
[concept-structs]: https://exercism.org/tracks/rust/concepts/structs
[ref-book-structs]: https://doc.rust-lang.org/book/ch05-01-defining-structs.html
[ref-book-update]: https://doc.rust-lang.org/book/ch05-01-defining-structs.html#creating-instances-with-struct-update-syntax
