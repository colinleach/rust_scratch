# About

## Mutable variables

A name defined with `let` keeps its value.
Adding [`mut`][ref-book-mut], short for *mutable*, allows the value to change:

```rust
let mut height = 10;
height = height + 5;
height; // => 15
```

Without `mut`, this does not compile.
The compiler's message suggests adding it:

```rust
let height = 10;
height = 15; // Error: cannot assign twice to immutable variable `height`
```

Rust makes the names that cannot change the normal case.
Someone who reads the code then has to follow only the few that are marked with `mut`.
The compiler warns about a `mut` that is not needed.

The type cannot change:

```rust
let mut height = 10;
height = 2.5; // Error: mismatched types
```

### Compound assignment

Each arithmetic and [bitwise operator][concept-bitwise-operations] has a [short form][ref-reference-assignment] that changes a variable:

```rust
let mut height = 10;
height += 5;
height -= 1;
height *= 2;
height; // => 28
```

There is no `++` or `--`, as there is in JavaScript and Java: write `count += 1`.

An assignment has no value of its own, so `a = b = 1` does not do what it does in those languages.

### Mutation and shadowing

A second `let` with the same name makes a new variable, which hides the first one.
This is called [*shadowing*][ref-book-shadowing], and needs no `mut`:

```rust
let height = 10;
let height = height as f64 * 1.5;
height; // => 15.0
```

Unlike an assignment, it can change the type.

A parameter cannot change either, and shadowing helps there, as in `let mut height = height;`.
With `mut` in front of the parameter, as in `fn grow(mut height: u32)`, this line is not needed.

In a loop, a `let` in the block does not help, since its variable ends with each round.

## `while`

[`while`][ref-book-while] repeats a block of code for as long as a condition is `true`:

```rust
fn days_to_fill(barrel: u32, rain_per_day: u32) -> u32 {
    let mut water = 0;
    let mut days = 0;
    while water < barrel {
        water += rain_per_day;
        days += 1;
    }
    days
}

days_to_fill(100, 30); // => 4
days_to_fill(0, 30); // => 0
```

The condition is checked before each round, so the block may not run at all.
As with `if`, it must be a `bool`, and needs no parentheses.

`days_to_fill(100, 0)` would never end.
When you write a loop, ask what brings it closer to its end.

## `loop`

[`loop`][ref-book-loops] repeats a block for ever, or until a `break` leaves it.
It suits a loop whose test is in the middle or at the end of the block:

```rust
let mut number = 1;
loop {
    number *= 2;
    if number > 100 {
        break;
    }
}
number; // => 128
```

Rust has no `do ... while`: this is how to write it.

`loop` is an expression, and `break` can give it a value:

```rust
let mut number = 1;
let first_above_100 = loop {
    number *= 2;
    if number > 100 {
        break number;
    }
};
first_above_100; // => 128
```

`while` cannot do this, since it may end without reaching a `break`.

`return` leaves the whole function, and so any loop in it.

## `continue`

`continue` skips the rest of the block, and goes on with the next round.
This adds up the numbers up to 10 that cannot be divided by 3:

```rust
let mut number = 0;
let mut total = 0;
while number < 10 {
    number += 1;
    if number % 3 == 0 {
        continue;
    }
    total += number;
}
total; // => 37
```

The change to `number` comes before the `continue`.
After it, the loop would never get past 3.

## Loops inside loops

`break` and `continue` belong to the innermost loop.
To leave an outer one, give it a [*label*][ref-example-loop], which starts with a single quote:

```rust
let mut a = 1;
'outer: loop {
    let mut b = 1;
    while b <= a {
        if a * b == 42 {
            break 'outer;
        }
        b += 1;
    }
    a += 1;
}
a; // => 7
```

## Other ways to repeat

To count, or to go through a collection, `for` is shorter and safer than `while`.
The [Ranges concept][concept-ranges] introduces it.
Many loops can also be written as a chain of [iterator methods][concept-iterators].

[concept-bitwise-operations]: https://exercism.org/tracks/rust/concepts/bitwise-operations
[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[concept-ranges]: https://exercism.org/tracks/rust/concepts/ranges
[ref-book-loops]: https://doc.rust-lang.org/book/ch03-05-control-flow.html#repetition-with-loops
[ref-book-mut]: https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html
[ref-book-shadowing]: https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html#shadowing
[ref-book-while]: https://doc.rust-lang.org/book/ch03-05-control-flow.html#streamlining-conditional-loops-with-while
[ref-example-loop]: https://doc.rust-lang.org/rust-by-example/flow_control/loop.html
[ref-reference-assignment]: https://doc.rust-lang.org/reference/expressions/operator-expr.html#compound-assignment-expressions
