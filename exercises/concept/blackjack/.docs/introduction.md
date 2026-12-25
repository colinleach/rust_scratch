# Introduction

## Pattern Matching

### `match`

`match` compares a value with a list of *patterns*, from top to bottom, and chooses the first one that fits:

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

- Each line is called an *arm*: a pattern, then `=>`, then an expression, then a comma.
- `|` separates patterns that share an arm.
- `_` fits every value, so it goes last.

Like `if`, `match` is an expression, and all its arms must give the same type.

### No value may be forgotten

A `match` must cover every value that the type allows.
Without the arm with `_`, this function would not compile, since there are many other strings:

```text
error[E0004]: non-exhaustive patterns: `&_` not covered
```

### Ranges and guards

A pattern for a number can be a range, which includes its end if it is written with `=`:

```rust
fn size(guests: u32) -> &'static str {
    match guests {
        0 => "nobody",
        1..=9 => "small",
        n if n % 2 == 1 => "large and odd",
        _ => "large",
    }
}

size(9); // => "small"
size(15); // => "large and odd"
size(20); // => "large"
```

- `n` in the third arm is a name, which fits any value and stands for it.
- `if` after a pattern adds a condition, called a *guard*.
  If the condition is `false`, `match` goes on with the next arm.
  So the compiler does not count such an arm when it checks that every value is covered.

`&'static str` is the type of text that is written into the program.
A function has to use it when it returns such text and it is not clear from its parameters where a `&str` comes from.
