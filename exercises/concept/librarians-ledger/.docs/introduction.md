# Introduction

## Folds

Many loops start with some value, and change it with each step:

```rust
let scores = [7, 2, 9];
let mut total = 0;
for score in &scores {
    total = total + score;
}
total; // => 18
```

`fold` does the same without a variable that changes:

```rust
let scores = [7, 2, 9];
scores.iter().fold(0, |total, score| total + score); // => 18
```

It takes two arguments:

- the starting value;
- a closure, which gets the result so far and the next value, and returns the new result.

The result so far is called the *accumulator*.
Here it is 0, then 7, then 9, then 18.

The methods `min` and `max` are often useful in a fold, since they give the smaller and the larger of two numbers:

```rust
3.min(7); // => 3
3.max(7); // => 7
```

For an empty series, the result is the starting value.

### Accumulators of other types

The accumulator can have another type than the values.
With a tuple or a struct, a fold can work out several things at once:

```rust
struct Count {
    wins: u32,
    losses: u32,
}

let scores = [7, 2, 9];
let count = scores.iter().fold(Count { wins: 0, losses: 0 }, |count, score| {
    if *score >= 5 {
        Count { wins: count.wins + 1, ..count }
    } else {
        Count { losses: count.losses + 1, ..count }
    }
});
count.wins; // => 2
```

An accumulator that is a vector or a string can be changed in place, if the parameter is `mut`.
The closure has to return it at the end:

```rust
let scores = [7, 2, 9];
let highest_first = scores.iter().fold(Vec::new(), |mut list, score| {
    list.insert(0, *score);
    list
});
highest_first; // => [9, 2, 7]
```

### `reduce`

`reduce` starts with the first value of the series, so it needs only the closure.
There may be no first value, so the result is an `Option`:

```rust
let words = ["fig", "banana", "kiwi"];
words.iter().copied().reduce(|a, b| if b.len() > a.len() { b } else { a }); // => Some("banana")
```

The accumulator has the same type as the values.
After `iter`, these are references, so `copied` comes first if the closure should get and return the values themselves.
