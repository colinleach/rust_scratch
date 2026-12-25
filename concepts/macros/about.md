# About

A [*macro*][ref-book-macros] is code that writes other code, when the program is compiled.
There are two kinds: those that you define with `macro_rules!`, and *procedural macros*.

## `macro_rules!`

Such a macro has one or more rules, each with a pattern and the code that replaces the call:

```rust
macro_rules! largest {
    ($only:expr) => {
        $only
    };
    ($first:expr, $($rest:expr),+) => {{
        let first = $first;
        let rest = largest!($($rest),+);
        if first > rest { first } else { rest }
    }};
}

largest!(3); // => 3
largest!(3, 9, 4); // => 9
```

The rules are tried from top to bottom, as in a [`match`][concept-pattern-matching].
A macro can call itself, as the second rule does.

The inner pair of braces makes the result a block, so that it can contain `let`, and still be used as an expression.

### Pieces of code

After the colon comes the [kind of code][ref-reference-fragments] that the variable stands for:

| Kind      | Stands for                                   |
| --------- | -------------------------------------------- |
| `expr`    | an expression, such as `2 + 3`               |
| `ident`   | a name                                       |
| `ty`      | a type                                       |
| `literal` | a literal, such as `42` or `"text"`          |
| `pat`     | a pattern                                    |
| `block`   | a block in braces                            |
| `tt`      | a single token, or anything between brackets |

An `expr` stays together, so if a macro turns `$number` into `2 * $number`, then `1 + 2` becomes `2 * (1 + 2)`, and not `2 * 1 + 2`.

### Repetition

| Written      | Matches                                  |
| ------------ | ---------------------------------------- |
| `$( ... ),*` | any number of times, separated by commas |
| `$( ... ),+` | at least once                            |
| `$( ... )?`  | at most once                             |

The separator can be another sign, or be left out.
`$(,)?` at the end allows a comma after the last argument.
This macro makes a `BTreeMap`, a map that keeps its keys in order:

```rust
use std::collections::BTreeMap;

macro_rules! map {
    ($($key:expr => $value:expr),* $(,)?) => {{
        let mut map = BTreeMap::new();
        $(map.insert($key, $value);)*
        map
    }};
}

let ages = map! {
    "Ada" => 36,
    "Bob" => 41,
};
ages; // => {"Ada": 36, "Bob": 41}
```

### Writing items

Macros can also define functions, types and implementations.
The standard library uses this to give the same [trait][concept-traits] to all the number types:

```rust
trait Describe {
    fn describe(&self) -> String;
}

macro_rules! describe_all {
    ($($kind:ty),*) => {
        $(impl Describe for $kind {
            fn describe(&self) -> String {
                format!("{self} is of type {}", stringify!($kind))
            }
        })*
    };
}

describe_all!(i32, f64, bool);
true.describe(); // => "true is of type bool"
```

`stringify!` turns code into text.

### Traps

- An argument that occurs twice in the result is also worked out twice.
  Store it in a variable first, as `largest!` does.
- Variables with `let` in a macro do not get mixed up with those of the caller, even if they have the same name.
- A macro has to be defined above the place where it is used.
  To use it in other crates, mark it with `#[macro_export]`.
- Error messages point into the finished code, and can be hard to understand.
  [`cargo expand`][web-cargo-expand] shows this code.

## Procedural macros

A [*procedural macro*][ref-reference-proc-macros] is a function that takes code and returns code.
It has to be in a crate of its own.
You have used the first of these already, or something like it:

- `#[derive(Debug)]` writes an implementation of a trait;
- attributes such as `#[tokio::main]` change the item below them;
- calls such as `sql!(...)` check their own little language.

[Crates][concept-crates] like `serde` offer more traits to derive.

## When to write one

First try a function, then a [generic one][concept-generics], and then a [trait][concept-traits].
They are easier to read, and give better error messages.
A macro is right for a number of arguments that varies, for code that repeats in a way no function can express, or for new notation that many places need.

[concept-crates]: https://exercism.org/tracks/rust/concepts/crates
[concept-generics]: https://exercism.org/tracks/rust/concepts/generics
[concept-pattern-matching]: https://exercism.org/tracks/rust/concepts/pattern-matching
[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[ref-book-macros]: https://doc.rust-lang.org/book/ch20-05-macros.html
[ref-reference-fragments]: https://doc.rust-lang.org/reference/macros-by-example.html#metavariables
[ref-reference-proc-macros]: https://doc.rust-lang.org/reference/procedural-macros.html
[web-cargo-expand]: https://github.com/dtolnay/cargo-expand
