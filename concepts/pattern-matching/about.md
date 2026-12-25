# About

## `match`

[`match`][ref-book-match] compares a value with a list of *patterns*, from top to bottom, and chooses the first one that fits:

```rust
fn wheels(vehicle: &str) -> u32 {
    match vehicle {
        "bicycle" => 2,
        "tricycle" => 3,
        "car" | "van" => 4,
        _ => 0,
    }
}

wheels("van"); // => 4
wheels("boat"); // => 0
```

It looks like `switch` in JavaScript and Java, but only one arm runs, and there is no `break`.

`match` is an expression, so it can be the result of a function, or go after `let`.
All its arms must give the same type.
An arm that needs more than one line has a block in braces, and then needs no comma.

A `String` cannot be compared with patterns directly.
Write `match name.as_str()`, which gives a [`&str`][concept-strings].

## Every value must be covered

The compiler checks that a `match` covers every value that the type allows, and names one that is missing:

```rust
fn is_even(number: u8) -> bool {
    match number % 2 { // Error: non-exhaustive patterns: `2_u8..=u8::MAX` not covered
        0 => true,
        1 => false,
    }
}
```

The compiler does not know that the remainder can only be 0 or 1.
The last arm often is `_`, which fits everything.

This check is most helpful with [enums][concept-enums], where it finds every place that has to change when a new case is added.

If a value should never occur, the arm can be `unreachable!()`, which is a panic.

An arm that can never be chosen gives a warning, for instance because it comes after `_`.

## Patterns

These are the simplest [patterns][ref-book-patterns]; [tuples][concept-tuples], [structs][concept-structs], [enums][concept-enums] and [slices][concept-slices] add their own.

| Pattern      | Fits                                              |
| ------------ | ------------------------------------------------- |
| `7`, `"car"` | this value                                        |
| `1..=9`      | the values of a [range][ref-book-ranges]          |
| `10..`       | 10 and everything above it                        |
| `a \| b`     | whatever fits one of the patterns                 |
| `n`          | anything, and names it                            |
| `n @ 1..=9`  | what fits the pattern after the `@`, and names it |
| `_`          | anything, without a name                          |

`format!` puts values into a text, as the [String Formatting concept][concept-string-formatting] shows:

```rust
fn describe(guests: u32) -> String {
    match guests {
        0 => "nobody".to_string(),
        n @ 1..=9 => format!("a small party of {n}"),
        n => format!("a crowd of {n}"),
    }
}

describe(4); // => "a small party of 4"
describe(40); // => "a crowd of 40"
```

### A name is not compared

A name in a pattern is always a new one, even if a variable with that name exists.
This is a common mistake:

```rust
let expected = 5;
let answer = match 7 {
    expected => "right",
    _ => "wrong",
};
answer; // => "right"
```

The first arm fits everything, and the compiler warns that the second can never be reached.
To compare with a variable, use `==`, or a guard.
A [constant][concept-basics], with its name in capital letters, can be used as a pattern.

## Guards

An `if` after a pattern is a [*guard*][ref-book-guards], a condition that has to be `true` as well:

```rust
fn size(guests: u32, chairs: u32) -> &'static str {
    match guests {
        0 => "nobody",
        n if n > chairs => "too many",
        _ => "fine",
    }
}

size(5, 4); // => "too many"
size(3, 4); // => "fine"
```

The compiler does not look into guards when it checks that every value is covered, so an arm without a guard has to come last.

## `match` or `if`

- `match` suits a choice between several values or ranges of one value.
- [`if`][concept-conditionals] suits a single condition, or conditions about different values.

`matches!` gives a `bool`, and saves a `match` with `true` and `false`:

```rust
let guests = 4;
matches!(guests, 1..=9); // => true
```

[concept-basics]: https://exercism.org/tracks/rust/concepts/basics
[concept-conditionals]: https://exercism.org/tracks/rust/concepts/conditionals
[concept-enums]: https://exercism.org/tracks/rust/concepts/enums
[concept-slices]: https://exercism.org/tracks/rust/concepts/slices
[concept-string-formatting]: https://exercism.org/tracks/rust/concepts/string-formatting
[concept-strings]: https://exercism.org/tracks/rust/concepts/strings
[concept-structs]: https://exercism.org/tracks/rust/concepts/structs
[concept-tuples]: https://exercism.org/tracks/rust/concepts/tuples
[ref-book-guards]: https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html#adding-conditionals-with-match-guards
[ref-book-match]: https://doc.rust-lang.org/book/ch06-02-match.html
[ref-book-patterns]: https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html
[ref-book-ranges]: https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html#matching-ranges-of-values-with-
