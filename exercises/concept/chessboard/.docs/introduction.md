# Introduction

## Ranges

A *range* is a series of values from a start to an end.
There are two forms:

- `1..5` leaves out the end: 1, 2, 3, 4;
- `1..=5` includes it: 1, 2, 3, 4, 5.

### Repeating with `for`

`for` runs a block once for each value of a range:

```rust
let mut total = 0;
for number in 1..=5 {
    total += number;
}
total; // => 15
```

In each round, `number` has the next value.
There is no counter to update, so this loop cannot run for ever.

If you do not need the value, write `_` in place of a name, as in `for _ in 0..3`.

`1..1` leaves out its only number, so it is empty, while `1..=1` has one value.
A range whose start is after its end is empty, too.
For an empty range, the block does not run.

### Steps

`step_by` goes on in larger steps.
The range needs parentheses:

```rust
let mut total = 0;
for number in (1..=10).step_by(3) {
    total += number; // 1, 4, 7 and 10
}
total; // => 22
```

### Testing with `contains`

`contains` says whether a value lies in a range:

```rust
(1..=5).contains(&5); // => true
(1..5).contains(&5); // => false
```

`contains` needs an `&` in front of the value, which lets it look at the value without taking it.

### Ranges as values

A range is a value, which a function can return.
The type of `1..=5` is `RangeInclusive`, with the type of its values in angle brackets:

```rust
use std::ops::RangeInclusive;

fn dice() -> RangeInclusive<u32> {
    1..=6
}

dice().contains(&7); // => false
```

`use` makes a name from the standard library available.

A range can also be made of characters.
A `char` is a single character, written between single quotes:

```rust
('a'..='e').contains(&'c'); // => true
```
