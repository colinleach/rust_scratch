# About

A [`HashSet`][ref-std-hash-set] is a collection in which each value occurs only once, like a [set][wiki-set] in mathematics.
Inside, it is a [hash map][concept-hash-maps] with keys but no values.

```rust
use std::collections::HashSet;

let mut guests = HashSet::new();
guests.insert("Ada"); // => true
guests.insert("Ada"); // => false
guests.len(); // => 1
```

[`insert`][ref-std-hash-set-insert] returns whether the value is new.
This makes it easy to find the first value that occurs twice:

```rust
fn first_repeated(text: &str) -> Option<char> {
    let mut seen = HashSet::new();
    text.chars().find(|c| !seen.insert(*c))
}

first_repeated("rustacean"); // => Some('a')
first_repeated("rust"); // => None
```

`contains` and `remove` take a reference to the value.
For a set of `String`, that can be a `&str`.

A search in a set takes about the same time however large it is, while a vector has to be searched from the start.
For a handful of values, a vector is just as good.

## Creating a set

```rust
let primes = HashSet::from([2, 3, 5, 7]);
primes.contains(&5); // => true
let letters: HashSet<char> = "banana".chars().collect();
letters.len(); // => 3
```

The values need the same traits as the keys of a map: `Eq` and `Hash`.
So there is no `HashSet<f64>`, and your own types have to derive them.

## Combining sets

| Method                       | Gives the values that are in | Operator   |
| ---------------------------- | ---------------------------- | ---------- |
| `a.union(&b)`                | `a` or `b`, or both          | `&a \| &b` |
| `a.intersection(&b)`         | both `a` and `b`             | `&a & &b`  |
| `a.difference(&b)`           | `a`, but not `b`             | `&a - &b`  |
| `a.symmetric_difference(&b)` | only one of the two          | `&a ^ &b`  |

The methods return [iterators][concept-iterators] with references to the values, and copy nothing.
The operators make a new set, with clones of the values:

```rust
let friday = HashSet::from(["Ada", "Bob", "Cyd"]);
let sunday = HashSet::from(["Bob", "Dan"]);
friday.union(&sunday).count(); // => 4
let both = &friday & &sunday;
both; // => {"Bob"}
```

To collect the references into a set with values of its own, add `copied()` or `cloned()`:

```rust
let friday = HashSet::from(["Ada".to_string(), "Bob".to_string()]);
let sunday = HashSet::from(["Bob".to_string()]);
let only_friday: HashSet<String> = friday.difference(&sunday).cloned().collect();
only_friday; // => {"Ada"}
```

To change a set in place, use `extend` to add values, and `retain` to keep only some of them:

```rust
let mut friday = HashSet::from(["Ada", "Bob"]);
let sunday = HashSet::from(["Bob", "Dan"]);
friday.retain(|name| sunday.contains(name));
friday; // => {"Bob"}
friday.extend(["Eve"]);
friday.len(); // => 2
```

These methods compare whole sets:

```rust
let small = HashSet::from([1, 2]);
let large = HashSet::from([1, 2, 3]);
small.is_subset(&large); // => true
large.is_superset(&small); // => true
small.is_disjoint(&HashSet::from([7])); // => true
```

Two sets are equal if they have the same values.

## The order

**The order is random**, and may change each time that the program runs.
If it matters, collect the values into a vector and sort it, or use a [`BTreeSet`][ref-std-btree-set], which is always sorted:

```rust
use std::collections::BTreeSet;

let letters: BTreeSet<char> = "banana".chars().collect();
letters; // => {'a', 'b', 'n'}
```

To remove duplicates from a vector that is sorted anyway, `dedup` needs no set at all.

[concept-hash-maps]: https://exercism.org/tracks/rust/concepts/hash-maps
[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[ref-std-btree-set]: https://doc.rust-lang.org/std/collections/struct.BTreeSet.html
[ref-std-hash-set]: https://doc.rust-lang.org/std/collections/struct.HashSet.html
[ref-std-hash-set-insert]: https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.insert
[wiki-set]: https://en.wikipedia.org/wiki/Set_(mathematics)#Basic_operations
