# Introduction

## Entry API

Often you want to change a value in a map, but the key may not be there yet.
With `get` and `insert` this takes several steps, and looks up the key twice.

`entry` takes a key, and gives its place in the map, called an *entry*, whether or not there is a value in it.
The key moves into the entry, so for a map with keys of type `String` it has to be a `String`.

### `or_insert`

`or_insert` puts a value into the entry if there is none.
If there is one already, it stays:

```rust
use std::collections::HashMap;

let mut stock = HashMap::from([("tea".to_string(), 5)]);
stock.entry("tea".to_string()).or_insert(1);
stock.entry("milk".to_string()).or_insert(1);
stock.get("tea"); // => Some(5)
stock.get("milk"); // => Some(1)
```

In both cases, the result is a mutable reference to the value that is in the map now.
With `*`, you can change that value:

```rust
let mut counts: HashMap<&str, u32> = HashMap::new();
for drink in ["tea", "milk", "tea"] {
    *counts.entry(drink).or_insert(0) += 1;
}
counts.get("tea"); // => Some(2)
```

This counts how often each drink occurs.
For a new drink, the entry starts with 0, and then 1 is added.

### `or_default`

`or_default` puts in the default value of the type: 0 for a number, and an empty `String` or `Vec`.
This is handy for collecting values in groups:

```rust
let mut by_length: HashMap<usize, Vec<String>> = HashMap::new();
for word in ["tea", "milk", "egg"] {
    by_length.entry(word.len()).or_default().push(word.to_string());
}
by_length.get(&3); // => Some(["tea", "egg"])
```

`push` needs no `*`, like any method call.

### `and_modify`

`and_modify` changes the value only if there is one, and can be followed by `or_insert` for the other case:

```rust
let mut stock = HashMap::from([("tea".to_string(), 5)]);
stock.entry("tea".to_string()).and_modify(|amount| *amount += 10).or_insert(1);
stock.entry("milk".to_string()).and_modify(|amount| *amount += 10).or_insert(1);
stock.get("tea"); // => Some(15)
stock.get("milk"); // => Some(1)
```

`|amount| *amount += 10` is a small function without a name.
Its parameter, between the bars, is a mutable reference to the value.
