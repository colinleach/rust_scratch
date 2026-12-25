# Introduction

## Slices

A *slice* is a reference to a series of values that belong to someone else.
Its type is `&[u32]`, or `&mut [u32]` if the values may change, with any other type in place of `u32`.

A slice can refer to all the values of a vector, or to some of them.
It also works for an *array*, such as `[7, 2, 9]`, which is like a vector that cannot grow.

### A part of the values

A range in square brackets picks out some of the values:

```rust
let scores = vec![7, 2, 9, 4];
&scores[1..3]; // => [2, 9]
&scores[2..]; // => [9, 4]
&scores[..2]; // => [7, 2]
```

As with strings, the end of the range is left out, and a range that goes past the end is a panic.
The values are not copied.

The start and the end can be calculated.
They have the type `usize`, like `scores.len()`.

### Going through a slice

A `for` loop goes through the values.
It gives a reference to each of them:

```rust
fn count_wins(scores: &[u32]) -> u32 {
    let mut wins = 0;
    for score in scores {
        if *score >= 5 {
            wins += 1;
        }
    }
    wins
}

count_wins(&[7, 2, 9, 4]); // => 2
```

A comparison needs the `*`, so this does not compile:

```rust
for score in &[7, 2, 9, 4] {
    score >= 5; // Error: mismatched types
}
```

Arithmetic, such as `total += score`, works without it.

To change the values, take a `&mut [u32]`:

```rust
fn add_bonus(scores: &mut [u32]) {
    for score in scores {
        *score += 1;
    }
}

let mut scores = vec![7, 2, 9];
add_bonus(&mut scores);
scores; // => [8, 3, 10]
```

If the position matters, loop over the positions instead:

```rust
let mut scores = vec![7, 2, 9];
for position in 0..scores.len() {
    if position > 0 {
        scores[position] += 1;
    }
}
scores; // => [7, 3, 10]
```

### Methods

Slices have `len` and `is_empty`, and `contains`, which looks for a value and takes a reference to it:

```rust
let scores = vec![7, 2, 9];
scores.contains(&9); // => true
```

All the methods of slices also work on vectors.
