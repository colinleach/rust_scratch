# Introduction

## Tuples

A *tuple* groups several values into one, in parentheses.
The values may have different types, and so the type of a tuple lists the type of each:

```rust
let book: (&str, u32) = ("Dune", 1965);
book; // => ("Dune", 1965)
```

A tuple can also contain another tuple, as in `("Dune", (1965, 412))`.

### Getting the values out

A dot and a position give one of the values, starting with 0:

```rust
let book = ("Dune", 1965);
book.0; // => "Dune"
book.1; // => 1965
```

A pattern after `let` names all the values at once, which is called *destructuring*:

```rust
let book = ("Dune", 1965);
let (title, year) = book;
title; // => "Dune"
year; // => 1965
```

`_` stands for a value that you do not need, and patterns can be nested:

```rust
let (title, (_, pages)) = ("Dune", (1965, 412));
pages; // => 412
```

### Functions with tuples

A tuple lets a function return more than one value:

```rust
fn divide(cakes: u32, people: u32) -> (u32, u32) {
    (cakes / people, cakes % people)
}

divide(14, 4); // => (3, 2)
```

### Comparing and matching

`==` compares tuples of the same type, value by value.

`match` can look at several values at the same time, if you put them in a tuple:

```rust
fn weather(is_sunny: bool, degrees: i32) -> &'static str {
    match (is_sunny, degrees) {
        (true, 25..) => "beach",
        (true, _) => "park",
        (false, _) => "museum",
    }
}

weather(true, 18); // => "park"
```

The pattern `25..` fits 25 and everything above it.
