# About

A [*fold*][wiki-fold] goes through a series, and builds up a single result step by step.
Other languages call it `reduce`, `inject` or `aggregate`.

## `fold`

[`fold`][ref-std-fold] takes a starting value and a [closure][concept-closures].
The closure gets the result so far, called the *accumulator*, and the next value, and returns the new accumulator:

```rust
let scores = [7, 2, 9];
scores.iter().fold(0, |total, score| total + score); // => 18
```

The type of the accumulator is up to you:

```rust
let answers = [true, false, true];
answers.iter().fold(0, |correct, answer| if *answer { correct + 1 } else { correct }); // => 2
let steps = [3, -5, 1];
let up_and_down = steps.iter().fold((0, 0), |(up, down), step| {
    if *step > 0 { (up + step, down) } else { (up, down - step) }
});
up_and_down; // => (4, 5)
```

A vector or string can be changed in place, which is faster than making a new one for each step:

```rust
let words = ["tea", "milk"];
let text = words.iter().fold(String::new(), |mut text, word| {
    text.push_str(word);
    text.push('.');
    text
});
text; // => "tea.milk."
```

`fold` goes from left to right, and `rfold` from right to left.

## `reduce`

[`reduce`][ref-std-reduce] starts with the first value, and returns an [Option][concept-options], since there may be none:

```rust
let words = ["fig", "banana", "kiwi"];
words.iter().copied().reduce(|a, b| if b.len() > a.len() { b } else { a }); // => Some("banana")
```

Use `reduce` where there is no good starting value, as for a maximum.

## `try_fold`

[`try_fold`][ref-std-try-fold] can stop early.
Its closure returns an `Option` or a [`Result`][concept-results], and the first `None` or `Err` ends the fold:

```rust
fn checked_sum(numbers: &[u8]) -> Option<u8> {
    numbers.iter().try_fold(0_u8, |sum, number| sum.checked_add(*number))
}

checked_sum(&[100, 50]); // => Some(150)
checked_sum(&[100, 200, 50]); // => None
```

## All the steps

[`scan`][ref-std-scan] gives every step of a fold, not only the last.
Its closure gets a mutable reference to the accumulator, and returns `Some` value for the new series:

```rust
let scores = [7, 2, 9];
let best_so_far: Vec<u32> = scores
    .iter()
    .scan(0, |best, score| {
        *best = (*best).max(*score);
        Some(*best)
    })
    .collect();
best_so_far; // => [7, 7, 9]
```

## What to choose

Nearly every method that gives a result could be written as a fold, but the special ones say more clearly what they do:

| Instead of a fold with | Write       |
| ---------------------- | ----------- |
| `a + x`                | `sum()`     |
| `a * x`                | `product()` |
| `a && f(x)`            | `all(f)`    |
| `a \|\| f(x)`          | `any(f)`    |
| `a.max(x)`             | `max()`     |
| `a + 1`                | `count()`   |

`all` and `any` also stop early, which `fold` never does.

A fold is good for a calculation in which each step needs only the result so far.
If the closure becomes long, or changes several things, a [loop][concept-loops] is easier to read, and just as fast.

[concept-closures]: https://exercism.org/tracks/rust/concepts/closures
[concept-loops]: https://exercism.org/tracks/rust/concepts/loops
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-results]: https://exercism.org/tracks/rust/concepts/results
[ref-std-fold]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.fold
[ref-std-reduce]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.reduce
[ref-std-scan]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.scan
[ref-std-try-fold]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.try_fold
[wiki-fold]: https://en.wikipedia.org/wiki/Fold_(higher-order_function)
