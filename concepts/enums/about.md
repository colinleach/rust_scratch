# About

An [`enum`][ref-book-enums] is a type whose value is exactly one of several *variants*.

```rust
#[derive(Debug, Clone, PartialEq)]
enum Size {
    Small,
    Large,
}

#[derive(Debug, Clone, PartialEq)]
enum Drink {
    Water,
    Tea(String),
    Coffee { size: Size, sugars: u32 },
}
```

There are three forms of variant:

- without data, like `Water`;
- with values in order, like `Tea`;
- with named fields, like `Coffee`.

In most other languages, an enum is only a list of names.
In Rust it also covers what others do with [tagged unions][wiki-tagged-union], sealed classes or a type field.

```rust
let drinks = vec![
    Drink::Water,
    Drink::Tea("mint".to_string()),
    Drink::Coffee { size: Size::Large, sugars: 2 },
];
drinks.len(); // => 3
```

## Matching

[`match`][ref-book-match] finds out which variant a value is, and its patterns [name the data][ref-book-patterns-bind]:

```rust
fn describe(drink: &Drink) -> String {
    match drink {
        Drink::Water => "water".to_string(),
        Drink::Tea(flavor) => format!("{flavor} tea"),
        Drink::Coffee { size: Size::Small, .. } => "a small coffee".to_string(),
        Drink::Coffee { sugars, .. } => format!("a large coffee with {sugars} sugars"),
    }
}

describe(&Drink::Tea("mint".to_string())); // => "mint tea"
describe(&Drink::Coffee { size: Size::Large, sugars: 2 }); // => "a large coffee with 2 sugars"
```

There is no other way to get at the data, so a program cannot ask a water for its flavor.

### Covering all variants

The compiler makes sure that no variant is forgotten:

```rust
fn is_hot(drink: &Drink) -> bool {
    match drink { // Error: non-exhaustive patterns: `&Drink::Coffee { .. }` not covered
        Drink::Water => false,
        Drink::Tea(_) => true,
    }
}
```

When you add a variant to an enum, this check leads you to every `match` that has to change.
An arm with `_` turns the check off, so prefer to list the variants.

### References

A match on a reference gives references to the data.
Here `sugars` is a `&u32`, so a guard has to use `*sugars`.

A match on the value itself moves the data out of it, unless the data is [`Copy`][concept-ownership]:

```rust
fn flavor(drink: Drink) -> String {
    match drink {
        Drink::Tea(flavor) => flavor,
        _ => "plain".to_string(),
    }
}

flavor(Drink::Tea("mint".to_string())); // => "mint"
```

### Shorter forms

If only one variant matters, [`matches!`][ref-std-matches] gives a `bool`, and `if let` gets at the data:

```rust
let drink = Drink::Tea("mint".to_string());
matches!(drink, Drink::Tea(_)); // => true
if let Drink::Tea(flavor) = &drink {
    println!("{flavor}"); // => mint
}
```

The [Options concept][concept-options] covers `if let`.

`use Drink::*;` allows the names of the variants without `Drink::`.
This is best kept inside a single function.

## Methods

Enums can have [methods][concept-methods], just like structs:

```rust
impl Size {
    fn milliliters(&self) -> u32 {
        match self {
            Size::Small => 200,
            Size::Large => 400,
        }
    }
}

Size::Large.milliliters(); // => 400
```

## Numbers for variants

An enum without data can have a [number for each variant][ref-reference-enums], and `as` gives it:

```rust
enum Level {
    Info = 1,
    Warning,
    Error = 10,
}

Level::Warning as u32; // => 2
Level::Error as u32; // => 10
```

There is no `as` for the other direction, since most numbers have no variant.

## Enums or structs

- A struct says *and*: a book has a title and a number of pages.
- An enum says *or*: a drink is a water, a tea or a coffee.

Together, they can describe data so that values that make no sense cannot be written down at all.
For instance, an enum with the variants `LoggedOut` and `LoggedIn(String)` is better than a struct with a `bool` and a name that is sometimes empty.

Two enums from the standard library are used everywhere: [`Option`][concept-options], for a value that may be missing, and [`Result`][concept-results], for something that may fail.

[concept-methods]: https://exercism.org/tracks/rust/concepts/methods
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-ownership]: https://exercism.org/tracks/rust/concepts/ownership
[concept-results]: https://exercism.org/tracks/rust/concepts/results
[ref-book-enums]: https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html
[ref-book-match]: https://doc.rust-lang.org/book/ch06-02-match.html
[ref-book-patterns-bind]: https://doc.rust-lang.org/book/ch06-02-match.html#patterns-that-bind-to-values
[ref-reference-enums]: https://doc.rust-lang.org/reference/items/enumerations.html
[ref-std-matches]: https://doc.rust-lang.org/std/macro.matches.html
[wiki-tagged-union]: https://en.wikipedia.org/wiki/Tagged_union
