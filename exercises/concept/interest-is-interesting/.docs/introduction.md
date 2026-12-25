# Introduction

## Loops

### Values that change

A name defined with `let` keeps its value.
To be able to change it, add `mut`, short for *mutable*:

```rust
let mut height = 10;
height = height + 5;
height; // => 15
```

There is a shorter way to write such a change, for each arithmetic operator:

```rust
let mut height = 10;
height += 5;
height *= 2;
height; // => 30
```

The value can change, but its type cannot.

A parameter cannot change either, so give its value to a new name, which may be the same as the old one:

```rust
fn grow(height: u32) -> u32 {
    let mut height = height;
    height += 5;
    height
}

grow(10); // => 15
```

`mut` in front of the parameter, as in `fn grow(mut height: u32)`, does the same.

### Repeating with `while`

`while` repeats a block of code for as long as a condition is `true`:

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
```

The condition is checked before each round.
If it is `false` at the start, the block does not run at all.

The variables are defined before the loop, so that they still exist after it.
The last line of the function, after the loop, is the result.

### Leaving a loop

`loop` repeats a block until something stops it, and `break` leaves the loop at once:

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

An `if` that only does something, like this one, needs no `else`.

`continue` skips the rest of the block, and goes on with the next round.

A loop whose condition never becomes `false` runs for ever, and the tests stop it with "One of the tests timed out".
