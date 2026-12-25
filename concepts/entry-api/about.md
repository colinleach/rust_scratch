# About

Changing a value in a [hash map][concept-hash-maps] has two cases: the key is there, or it is not.
With `get` and `insert`, the key is looked up twice:

```rust
use std::collections::HashMap;

let mut stock: HashMap<String, u32> = HashMap::new();
let old = stock.get("tea").copied().unwrap_or(0);
stock.insert("tea".to_string(), old + 1);
```

`entry` looks up the key once, and gives its place in the map, whether or not there is a value in it.

The key moves into the entry.
If you have a `&str` and the keys are of type `String`, that means making a `String`, even if the key is there already.
Where this matters, try `get_mut` first.

## Adding a value if there is none

[`or_insert`][ref-book-entry] puts a value into an empty entry, and leaves a full one alone.
In both cases it returns a mutable reference to the value in the map:

```rust
let mut counts: HashMap<char, u32> = HashMap::new();
for c in "banana".chars() {
    *counts.entry(c).or_insert(0) += 1;
}
counts.get(&'a'); // => Some(3)
```

There are three relatives:

- [`or_default`][ref-std-or-default] puts in the default value of the type: 0, `false`, or an empty string or collection;
- `or_insert_with` takes a function, and calls it only if there is no value;
- `or_insert_with_key` does the same, and gives the function a reference to the key.

```rust
let mut by_length: HashMap<usize, Vec<&str>> = HashMap::new();
for word in ["tea", "milk", "egg"] {
    by_length.entry(word.len()).or_default().push(word);
}
by_length.get(&3); // => Some(["tea", "egg"])
```

`or_insert_with` is better than `or_insert` if the value takes time to work out.
This remembers the results of a slow function:

```rust
fn slow_square(number: u64) -> u64 {
    println!("working out {number}");
    number * number
}

let mut squares: HashMap<u64, u64> = HashMap::new();
for number in [4, 7, 4] {
    squares.entry(number).or_insert_with(|| slow_square(number));
}
// => working out 4
// => working out 7
```

With `or_insert(slow_square(number))`, the function would have been called three times.

## Changing a value if there is one

[`and_modify`][ref-std-and-modify] takes a [closure][concept-closures], and calls it with a mutable reference to the value, if there is one.
It returns the entry, so `or_insert` can follow:

```rust
let mut best = HashMap::from([("Ada", 5)]);
for (name, score) in [("Ada", 9), ("Bob", 4), ("Ada", 7)] {
    best.entry(name).and_modify(|old| *old = score.max(*old)).or_insert(score);
}
best.get("Ada"); // => Some(9)
best.get("Bob"); // => Some(4)
```

The order matters: with `or_insert` first, there would be no entry left to modify.

If the first value can be treated like the later ones, `*map.entry(key).or_insert(0) += 1` is shorter.

## Matching on an entry

An [`Entry`][ref-std-entry] is an [enum][concept-enums] with the variants `Occupied` and `Vacant`.
Matching on it allows more, such as removing the value:

```rust
use std::collections::hash_map::Entry;

fn sell(stock: &mut HashMap<&'static str, u32>, item: &'static str) -> bool {
    match stock.entry(item) {
        Entry::Occupied(mut entry) => {
            *entry.get_mut() -= 1;
            if *entry.get() == 0 {
                entry.remove();
            }
            true
        }
        Entry::Vacant(_) => false,
    }
}

let mut stock = HashMap::from([("tea", 1)]);
sell(&mut stock, "tea"); // => true
sell(&mut stock, "tea"); // => false
```

A `BTreeMap` has the same methods.

[concept-closures]: https://exercism.org/tracks/rust/concepts/closures
[concept-enums]: https://exercism.org/tracks/rust/concepts/enums
[concept-hash-maps]: https://exercism.org/tracks/rust/concepts/hash-maps
[ref-book-entry]: https://doc.rust-lang.org/book/ch08-03-hash-maps.html#adding-a-key-and-value-only-if-a-key-isnt-present
[ref-std-and-modify]: https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html#method.and_modify
[ref-std-entry]: https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html
[ref-std-or-default]: https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html#method.or_default
