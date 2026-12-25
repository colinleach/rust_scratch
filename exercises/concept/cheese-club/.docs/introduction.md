# Introduction

## Iterators

An *iterator* gives a series of values, one after the other.
Every `for` loop uses one.

`iter` makes an iterator over the values of a slice or vector, which gives a reference to each.
A range such as `1..=5` is an iterator already.

Iterators have methods that do the work of a loop, and can be chained:

```rust
let scores = [7, 2, 9];
let doubled: Vec<u32> = scores.iter().map(|score| score * 2).collect();
doubled; // => [14, 4, 18]
```

- `map` calls a closure on each value, and gives the results.
- `collect` puts all the values into a collection.
  It can make several types, so you have to say which one, for instance with `let doubled: Vec<u32>`.
  As the result of a function, the type is known already.

### Methods that change the series

These return a new iterator:

| Method        | The new iterator gives                        |
| ------------- | --------------------------------------------- |
| `map(f)`      | the result of `f` for each value              |
| `filter(f)`   | the values for which `f` returns `true`       |
| `enumerate()` | tuples of the position, from 0, and the value |
| `zip(other)`  | tuples of a value from each of two series     |
| `copied()`    | the values themselves, instead of references  |

```rust
let names = ["Ada", "Bob", "Cyd"];
let numbered: Vec<String> = names
    .iter()
    .enumerate()
    .map(|(position, name)| format!("{position}:{name}"))
    .collect();
numbered; // => ["0:Ada", "1:Bob", "2:Cyd"]
```

`zip` takes anything that a `for` loop accepts, and stops at the end of the shorter series:

```rust
let names = ["Ada", "Bob", "Cyd"];
let ages = [36, 41];
let pairs: Vec<(&str, u32)> = names.iter().copied().zip(ages).collect();
pairs; // => [("Ada", 36), ("Bob", 41)]
```

`filter` only looks at the values, so its closure gets a reference to each.
After `iter`, that is a reference to a reference, and `**` gets to the value:

```rust
let scores = [7, 2, 9];
scores.iter().filter(|score| **score >= 5).count(); // => 2
let wins: Vec<u32> = scores.iter().copied().filter(|score| *score >= 5).collect();
wins; // => [7, 9]
```

After `copied`, one `*` is enough.

These methods are *lazy*: nothing happens until something asks for the values.

### Methods that give a result

These go through the series:

| Method      | Result                                     |
| ----------- | ------------------------------------------ |
| `collect()` | a collection of all the values             |
| `sum()`     | the sum, whose type has to be known        |
| `count()`   | the number of values                       |
| `any(f)`    | whether `f` returns `true` for some value  |
| `all(f)`    | whether `f` returns `true` for every value |

```rust
let scores = [7, 2, 9];
let total: u32 = scores.iter().sum();
total; // => 18
scores.iter().all(|score| *score > 1); // => true
scores.iter().any(|score| *score > 9); // => false
```
