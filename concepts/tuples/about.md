# About

A [*tuple*][ref-book-tuples] groups a fixed number of values, which may have different types:

```rust
let book: (&str, u32) = ("Dune", 1965);
book; // => ("Dune", 1965)
```

The type lists the type of each value, so `(&str, u32)` and `(u32, &str)` are different types.
Neither the number of values nor their types can change.

## Getting the values out

A dot and a position give one of the values, starting with 0.
The position has to be written as a number, since it decides the type of the result:

```rust
let book = ("Dune", 1965);
book.0; // => "Dune"
```

```rust
let book = ("Dune", 1965);
book.2; // Error: no field `2` on type
```

If the variable is [`mut`][concept-loops], a single value can be changed:

```rust
let mut score = (3, 1);
score.1 += 1;
score; // => (3, 2)
```

### Destructuring

A pattern names all the values at once, which is called [*destructuring*][ref-book-destructuring]:

```rust
let book = ("Dune", 1965);
let (title, year) = book;
year; // => 1965
```

The pattern has to have the shape of the tuple:

- `_` stands for one value that you do not need;
- `..` stands for any number of them;
- patterns can be nested.

```rust
let (title, (_, pages)) = ("Dune", (1965, 412));
pages; // => 412
let (first, .., last) = (1, 2, 3, 4);
first + last; // => 5
```

A pattern can also be used for a parameter:

```rust
fn is_old((_, year): (&str, u32)) -> bool {
    year < 2000
}

is_old(("Dune", 1965)); // => true
```

Two variables can exchange their values without a third:

```rust
let (mut a, mut b) = (1, 2);
(a, b) = (b, a);
a; // => 2
```

## Returning several values

A function returns one value, but that can be a tuple:

```rust
fn divide(cakes: u32, people: u32) -> (u32, u32) {
    (cakes / people, cakes % people)
}

let (each, left) = divide(14, 4);
each; // => 3
left; // => 2
```

## Comparing

`==` compares value by value, and `<` goes from left to right, until two values differ:

```rust
(1, "b") == (1, "b"); // => true
(1, "b") < (2, "a"); // => true
```

Both tuples must have the same shape and comparable types.

## Matching on several values

With a tuple, [`match`][concept-pattern-matching] can look at several values at the same time:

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

This is often clearer than an `if` inside another one, and the compiler checks that no combination is missing.

## Special cases

A tuple of one value needs a comma, as in `(5,)`.
`(5)` is only the number 5 in parentheses.

The [empty tuple `()`][ref-std-unit] is called *unit*.
It is the result of a function or a block that has nothing to return, such as one that ends with a semicolon.
A function with no `->` returns it, such as this one, which [prints][concept-string-formatting] a text:

```rust
fn greet(name: &str) {
    println!("Hello, {name}!");
}

let result = greet("Ferris");
result; // => ()
```

If an error message says "found `()`", look for a missing expression, or a semicolon too many.

## Tuples or structs

`book.0` does not say what it means.
A tuple suits values that belong together for a moment, such as the two results of a function.
For data that is used in several places, a [struct][concept-structs] gives each value a name.

[concept-loops]: https://exercism.org/tracks/rust/concepts/loops
[concept-pattern-matching]: https://exercism.org/tracks/rust/concepts/pattern-matching
[concept-string-formatting]: https://exercism.org/tracks/rust/concepts/string-formatting
[concept-structs]: https://exercism.org/tracks/rust/concepts/structs
[ref-book-destructuring]: https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html#destructuring-to-break-apart-values
[ref-book-tuples]: https://doc.rust-lang.org/book/ch03-02-data-types.html#the-tuple-type
[ref-std-unit]: https://doc.rust-lang.org/std/primitive.unit.html
