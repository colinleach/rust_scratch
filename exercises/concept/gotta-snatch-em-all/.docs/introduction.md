# Introduction

## Hash Sets

A `HashSet` is a collection in which each value occurs only once.
It is like a hash map that has only keys, and it can tell very quickly whether a value is in it.

```rust
use std::collections::HashSet;

let mut guests: HashSet<String> = HashSet::new();
guests.insert("Ada".to_string()); // => true
guests.insert("Ada".to_string()); // => false
guests.len(); // => 1
```

`insert` returns `true` if the value is new, and `false` if it was in the set already.

`contains` and `remove` take a reference, and for a set of `String`, a `&str` will do:

```rust
guests.contains("Ada"); // => true
guests.remove("Bob"); // => false
```

`HashSet::from` makes a set from an array, and `collect` from an iterator.
Both drop the values that occur more than once:

```rust
let drinks = HashSet::from(["tea", "milk", "tea"]);
drinks.len(); // => 2
let scores: HashSet<u32> = [7, 2, 7, 7].iter().copied().collect();
scores.len(); // => 2
```

### Combining sets

| Method               | Gives the values that are in |
| -------------------- | ---------------------------- |
| `a.union(&b)`        | `a` or `b`, or both          |
| `a.intersection(&b)` | both `a` and `b`             |
| `a.difference(&b)`   | `a`, but not `b`             |

Each of them returns an iterator, with references to the values:

```rust
let friday = HashSet::from(["Ada", "Bob", "Cyd"]);
let sunday = HashSet::from(["Bob", "Dan"]);
friday.union(&sunday).count(); // => 4
friday.difference(&sunday).count(); // => 2
let both: Vec<&&str> = friday.intersection(&sunday).collect();
both; // => ["Bob"]
```

To get a set or vector with values of its own, add `copied()`, or `cloned()` for a type such as `String`:

```rust
let friday = HashSet::from(["Ada".to_string(), "Bob".to_string()]);
let sunday = HashSet::from(["Bob".to_string()]);
let only_friday: Vec<String> = friday.difference(&sunday).cloned().collect();
only_friday; // => ["Ada"]
```

### The order

As with a hash map, **the order is random**.
If it matters, collect the values into a vector, and call `sort`.

`sort` changes the vector itself, and returns nothing:

```rust
let guests = HashSet::from(["Bob".to_string(), "Ada".to_string()]);
let mut names: Vec<String> = guests.iter().cloned().collect();
names.sort();
names; // => ["Ada", "Bob"]
```
