# Introduction

## Conditionals

### Comparisons

These operators compare two values, and give a `bool`:

| Operator   | Meaning                             |
| ---------- | ----------------------------------- |
| `==`, `!=` | equal, not equal                    |
| `<`, `<=`  | less than, less than or equal       |
| `>`, `>=`  | greater than, greater than or equal |

```rust
3 < 5; // => true
3 == 5; // => false
```

Both sides must have the same type.

### Choosing with `if`

`if` chooses between two blocks of code:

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

The condition needs no parentheses, but the braces are compulsory.
The condition must be a `bool`.

`if` is an *expression*: it has a value, which is the last expression of the block that was chosen.
So it can be the result of a function, or go after `let`.
As in a function, a semicolon after that last expression would throw the value away.

After `let`, the whole statement ends with a semicolon:

```rust
let age = 8;
let price = if age < 12 { 4.5 } else { 9.0 };
price; // => 4.5
```

Both blocks must give a value of the same type.

### More than two choices

`else if` adds more conditions.
They are tried from top to bottom, and the first one that is `true` decides:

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

The second condition does not need to say `age >= 3`, since it is tried only if the first one was `false`.

### Constants

A number in the middle of a condition or a calculation does not say what it means.
`const` gives it a name, outside of the functions, so that all of them can use it:

```rust
const CHILD_PRICE: f64 = 4.5;

fn child_tickets(children: u32) -> f64 {
    children as f64 * CHILD_PRICE
}

child_tickets(2); // => 9.0
```

The type of a constant has to be given, and by convention its name is in capital letters.
