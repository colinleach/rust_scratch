# About

## Comparisons

The [comparison operators][ref-reference-comparison] give a `bool`:

| Operator   | Meaning                             |
| ---------- | ----------------------------------- |
| `==`, `!=` | equal, not equal                    |
| `<`, `<=`  | less than, less than or equal       |
| `>`, `>=`  | greater than, greater than or equal |

```rust
3 < 5; // => true
3 == 5; // => false
```

Both sides must have the same type:

```rust
let age: u32 = 12;
age > 11.5; // Error: mismatched types
```

Comparisons come after arithmetic, and before `&&` and `||`, so a test for a range needs no parentheses:

```rust
let age = 12;
age >= 10 && age < 10 + 10; // => true
```

After `as`, a `<` needs parentheses in front of it, since the compiler takes it for the start of a type such as `Vec<u32>`:

```rust
let age = 12.5;
(age as u32) < 20; // => true
```

```rust
let age = 12.5;
age as u32 < 20; // Error: `<` is interpreted as a start of generic arguments
```

Comparisons cannot be chained, as they can in Python:

```rust
let age = 12;
10 <= age < 20; // Error: comparison operators cannot be chained
```

The [Ranges concept][concept-ranges] shows a shorter way to write this test.

The operators also work on many other types, such as `bool` and [strings][concept-strings].

## `if` expressions

[`if`][ref-book-if] chooses between blocks of code:

```rust
fn ticket_price(age: u32) -> f64 {
    if age < 12 {
        4.5
    } else {
        9.0
    }
}

ticket_price(8); // => 4.5
```

The condition needs no parentheses, and the compiler warns about them, but the braces are compulsory.

The condition must be a `bool`.
A number does not count as true or false, as it does in Python and JavaScript:

```rust
let visitors = 3;
if visitors { // Error: mismatched types
}
```

Write what you mean instead, such as `visitors != 0`.

### The value of an `if`

`if` is an expression, whose value is the last expression of the block that was chosen.
Rust has no `? :` operator, since `if` [does the same][ref-book-let-if]:

```rust
let age = 8;
let price = if age < 12 { 4.5 } else { 9.0 };
price; // => 4.5
```

This gives two rules, whenever the value is used:

- there must be an `else`, since there has to be a value in every case;
- the blocks must give the same type.

```rust
let age = 8;
let price = if age < 12 { 4.5 } else { 9 }; // Error: `if` and `else` have incompatible types
```

An `if` that only does something, and has no value, needs no `else`.
That is useful once values can change, as in the [Loops concept][concept-loops].

### More than two choices

`else if` adds more conditions, which are tried from top to bottom.
The first one that is `true` decides, so the order matters:

```rust
fn ticket_price_by_age(age: u32) -> f64 {
    if age < 3 {
        0.0
    } else if age < 12 {
        4.5
    } else {
        9.0
    }
}

ticket_price_by_age(2); // => 0.0
ticket_price_by_age(12); // => 9.0
```

Here each condition can rely on the ones above it having been `false`.
With the first two exchanged, nobody would get in for free.

For many choices on one value, [`match`][concept-pattern-matching] is often clearer.

## Leaving a function early

`return` inside an `if` leaves the function at once.
This can keep special cases out of the way of the main calculation:

```rust
fn price_per_person(total: u32, people: u32) -> u32 {
    if people == 0 {
        return 0;
    }
    total / people
}

price_per_person(90, 0); // => 0
price_per_person(90, 3); // => 30
```

## Comparing floating-point numbers

`==` on floating-point numbers is rarely useful, because of rounding errors.
Check whether the numbers are close to each other instead:

```rust
0.1 + 0.2 == 0.3; // => false
(0.1_f64 + 0.2 - 0.3).abs() < 1e-9; // => true
```

There is one special value, `f64::NAN`, "not a number", which is the result of `0.0 / 0.0`.
It is not equal to anything, even itself, and is neither less nor greater than any number.

## Unnecessary `if`

A condition already is a `bool`, so an `if` that only gives `true` or `false` can go:

```rust
fn is_child(age: u32) -> bool {
    age < 12
}

is_child(8); // => true
```

`min`, `max` and `clamp` replace other common uses:

```rust
12.min(10); // => 10
12.max(10); // => 12
12.clamp(0, 10); // => 10
```

[concept-loops]: https://exercism.org/tracks/rust/concepts/loops
[concept-pattern-matching]: https://exercism.org/tracks/rust/concepts/pattern-matching
[concept-ranges]: https://exercism.org/tracks/rust/concepts/ranges
[concept-strings]: https://exercism.org/tracks/rust/concepts/strings
[ref-book-if]: https://doc.rust-lang.org/book/ch03-05-control-flow.html#if-expressions
[ref-book-let-if]: https://doc.rust-lang.org/book/ch03-05-control-flow.html#using-if-in-a-let-statement
[ref-reference-comparison]: https://doc.rust-lang.org/reference/expressions/operator-expr.html#comparison-operators
