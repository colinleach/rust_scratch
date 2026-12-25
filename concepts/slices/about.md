# About

A [*slice*][ref-book-slices] is a reference to a series of values that belong to someone else.
Its type is `&[T]`, or `&mut [T]` if the values may change, where `T` stands for the type of the values.

A slice stores only where the values start, and how many there are.
So it costs nothing to make one, however long it is.

## Slices as parameters

A function that takes a slice accepts vectors, arrays and other slices:

```rust
fn best(scores: &[u32]) -> u32 {
    let mut best = 0;
    for score in scores {
        best = best.max(*score);
    }
    best
}

let scores = vec![7, 2, 9];
best(&scores); // => 9
best(&[3, 4]); // => 4
best(&scores[..2]); // => 7
```

This is why `&[T]` is a better type for a parameter than `&Vec<T>`.
`&str` is to `String` what `&[T]` is to `Vec<T>`.

## Ranges as positions

```rust
let scores = [7, 2, 9, 4];
&scores[1..3]; // => [2, 9]
&scores[1..=3]; // => [2, 9, 4]
&scores[2..]; // => [9, 4]
&scores[..]; // => [7, 2, 9, 4]
```

A range outside the slice is a panic:

```rust
let scores = vec![7, 2, 9, 4];
&scores[2..6]; // Panics: range end index 6 out of range for slice of length 4
```

The length is unsigned, so `scores.len() - 7` is a panic if there are fewer than 7 values.
`saturating_sub` stops at 0 instead:

```rust
let scores = [7, 2, 9, 4];
&scores[scores.len().saturating_sub(7)..]; // => [7, 2, 9, 4]
```

`get` returns an [Option][concept-options], and never panics:

```rust
let scores = [7, 2, 9, 4];
scores.get(1); // => Some(2)
scores.get(2..6); // => None
```

## Loops

A `for` loop over a slice gives a reference to each value:

- `for score in scores`, where `scores` is a `&[u32]`, gives a `&u32`;
- the same with a `&mut [u32]` gives a `&mut u32`.

If you have a vector and not a slice, write `for score in &scores` or `for score in &mut scores`.

```rust
let mut scores = vec![7, 2, 9];
for score in &mut scores {
    *score += 1;
}
scores; // => [8, 3, 10]
```

The pattern `&score` takes the value out of the reference, so that the block needs no `*`:

```rust
let scores = [7, 2, 9];
let mut wins = 0;
for &score in &scores {
    if score >= 5 {
        wins += 1;
    }
}
wins; // => 2
```

For the position together with the value, use `enumerate`, one of the [iterator methods][concept-iterators]:

```rust
for (position, score) in ["gold", "silver"].iter().enumerate() {
    println!("{position}: {score}");
}
// => 0: gold
// => 1: silver
```

## Methods

These are some of the [many methods][ref-std-slice] of slices, all of which also work on vectors:

```rust
let scores = [7, 2, 9, 4];
scores.contains(&9); // => true
scores.starts_with(&[7, 2]); // => true
scores.first(); // => Some(7)
scores.last(); // => Some(4)
[scores.as_slice(), &[1]].concat(); // => [7, 2, 9, 4, 1]
["a", "b"].join("-"); // => "a-b"
scores[1..].to_vec(); // => [2, 9, 4]
```

`first` and `last` return an [Option][concept-options], since the slice may be empty.
`to_vec` copies the values into a new vector.

With a mutable slice, the values can be changed and moved around, but their number stays the same:

```rust
let mut scores = [7, 2, 9, 4];
scores.swap(0, 3);
scores; // => [4, 2, 9, 7]
scores.sort();
scores; // => [2, 4, 7, 9]
scores.reverse();
scores; // => [9, 7, 4, 2]
scores[1..].fill(0);
scores; // => [9, 0, 0, 0]
```

`windows` and `chunks` go through a slice in parts:

```rust
for week in [1, 2, 3, 4, 5].chunks(2) {
    println!("{week:?}");
}
// => [1, 2]
// => [3, 4]
// => [5]
```

## Returning a slice

A function can return a part of the slice that it was given:

```rust
fn without_first(scores: &[u32]) -> &[u32] {
    &scores[1..]
}

without_first(&[7, 2, 9]); // => [2, 9]
```

The result borrows from the argument, so the vector cannot change while the result is in use.

## Slice patterns

[`match`][concept-pattern-matching] can look at the [length and the values][ref-reference-slice-patterns] of a slice:

```rust
fn describe(names: &[&str]) -> String {
    match names {
        [] => "nobody".to_string(),
        [name] => format!("only {name}"),
        [first, .., last] => format!("{first} to {last}"),
    }
}

describe(&["Ada"]); // => "only Ada"
describe(&["Ada", "Bob", "Cyd"]); // => "Ada to Cyd"
```

[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-pattern-matching]: https://exercism.org/tracks/rust/concepts/pattern-matching
[ref-book-slices]: https://doc.rust-lang.org/book/ch04-03-slices.html
[ref-reference-slice-patterns]: https://doc.rust-lang.org/reference/patterns.html#slice-patterns
[ref-std-slice]: https://doc.rust-lang.org/std/primitive.slice.html
