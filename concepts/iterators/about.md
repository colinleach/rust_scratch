# About

An [*iterator*][ref-book-iterators] gives a series of values, one after the other.
Its method `next` returns the next value as an [Option][concept-options], and `None` at the end:

```rust
let scores = [7, 2];
let mut iterator = scores.iter();
iterator.next(); // => Some(7)
iterator.next(); // => Some(2)
iterator.next(); // => None
```

A `for` loop does this for you.

## Three ways to start

| Method        | Gives    | The collection afterwards |
| ------------- | -------- | ------------------------- |
| `iter()`      | `&T`     | is unchanged              |
| `iter_mut()`  | `&mut T` | may have changed          |
| `into_iter()` | `T`      | has moved, and is gone    |

A `for` loop over `&scores`, `&mut scores` or `scores` does the same as these three.

```rust
let names = vec!["Ada".to_string(), "Bob".to_string()];
let shouted: Vec<String> = names.into_iter().map(|name| name + "!").collect();
shouted; // => ["Ada!", "Bob!"]
```

Ranges, `chars`, `lines`, `split`, and the `keys` and `values` of a [hash map][concept-hash-maps] are iterators, too.

## Adapters

Methods that turn one iterator into another are called [*adapters*][ref-std-iterator].
They can be chained, so that a program reads as a list of steps:

```rust
let scores = [7, 2, 9, 4];
let result: Vec<u32> = scores
    .iter()
    .filter(|score| **score > 3)
    .map(|score| score * 10)
    .collect();
result; // => [70, 90, 40]
```

| Method                 | The new iterator gives                               |
| ---------------------- | ---------------------------------------------------- |
| `map(f)`               | the result of `f` for each value                     |
| `filter(f)`            | the values for which `f` returns `true`              |
| `filter_map(f)`        | the values in the `Some` results of `f`              |
| `flat_map(f)`          | all the values of the series that `f` returns        |
| `enumerate()`          | tuples of the position and the value                 |
| `zip(other)`           | tuples of a value from each of two series            |
| `chain(other)`         | the values of one series, then those of another      |
| `rev()`                | the values from the last to the first                |
| `take(n)`, `skip(n)`   | only the first `n` values, or all but these          |
| `take_while(f)`        | the values before the first for which `f` is `false` |
| `step_by(n)`           | every `n`-th value                                   |
| `copied()`, `cloned()` | the values instead of references                     |

```rust
let odd: Vec<u32> = ["1", "x", "3"].iter().filter_map(|text| text.parse().ok()).collect();
odd; // => [1, 3]
let letters: String = ["ab", "cd"].iter().flat_map(|word| word.chars().rev()).collect();
letters; // => "badc"
```

### References to references

`filter` must not take the values, so its closure gets a reference to each.
After `iter`, that is a `&&u32`.
There are three ways to deal with it:

```rust
let scores = [7, 2, 9];
scores.iter().filter(|score| **score > 3).count(); // => 2
scores.iter().filter(|&&score| score > 3).count(); // => 2
scores.iter().copied().filter(|&score| score > 3).count(); // => 2
```

### Laziness

Adapters are *lazy*: they do nothing until something asks for the values.
The compiler warns about an adapter whose result is not used:

```rust
let scores = [7, 2, 9];
let _ = scores.iter().map(|score| println!("{score}"));
println!("nothing was printed"); // => nothing was printed
```

For the same reason, a series can be endless, as long as something stops asking:

```rust
let squares: Vec<u32> = (1..).map(|n| n * n).take_while(|square| *square < 30).collect();
squares; // => [1, 4, 9, 16, 25]
```

No vectors are made between the steps, so a chain is as fast as a loop.

## Consumers

These methods go through the series, and give a result:

| Method               | Result                                                  |
| -------------------- | ------------------------------------------------------- |
| `collect()`          | a collection                                            |
| `sum()`, `product()` | the sum or product                                      |
| `count()`            | the number of values                                    |
| `min()`, `max()`     | the smallest or largest value, as an `Option`           |
| `any(f)`, `all(f)`   | whether `f` is `true` for some value, or for all        |
| `find(f)`            | the first value for which `f` is `true`, as an `Option` |
| `position(f)`        | its position, as an `Option`                            |
| `for_each(f)`        | nothing, but `f` is called for each value               |
| `fold(start, f)`     | a value that is built up step by step                   |

`any`, `all`, `find` and `position` stop as soon as the answer is known.
For an empty series, `all` is `true`, and `any` is `false`.

The [Folds concept][concept-folds] covers `fold`.

### `collect`

[`collect`][ref-std-collect] can make many types, and the type decides which:

```rust
use std::collections::BTreeMap;

let word: String = ['R', 'u', 's', 't'].iter().collect();
word; // => "Rust"
let lengths: BTreeMap<&str, usize> = ["tea", "milk"].into_iter().map(|w| (w, w.len())).collect();
lengths; // => {"milk": 4, "tea": 3}
let halves = [2.0, 3.0].iter().map(|x| x / 2.0).collect::<Vec<f64>>();
halves; // => [1.0, 1.5]
```

`Vec<_>` lets the compiler work out the type of the values.

It can also collect [results][concept-results], and stops at the first error:

```rust
let numbers: Result<Vec<u32>, _> = ["1", "2"].iter().map(|text| text.parse::<u32>()).collect();
numbers; // => Ok([1, 2])
```

`sum` and `product` need to know the type as well: `let total: u32 = ...`, or `sum::<u32>()`.

## Used up

An iterator can be used only once, since the methods take it by value.
Call `iter` again to start from the beginning.

## Iterator or loop

A chain suits a series of clear steps.
A loop suits code that changes several things, or leaves early in several places.
Both are good Rust.

[concept-folds]: https://exercism.org/tracks/rust/concepts/folds
[concept-hash-maps]: https://exercism.org/tracks/rust/concepts/hash-maps
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-results]: https://exercism.org/tracks/rust/concepts/results
[ref-book-iterators]: https://doc.rust-lang.org/book/ch13-02-iterators.html
[ref-std-collect]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.collect
[ref-std-iterator]: https://doc.rust-lang.org/std/iter/trait.Iterator.html
