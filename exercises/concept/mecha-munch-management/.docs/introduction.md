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

let mut settings = HashMap::from([("color", "red")]);
settings.entry("color").or_insert("blue");
settings.entry("size").or_insert("small");
settings.get("color"); // => Some("red")
settings.get("size"); // => Some("small")
```

In both cases, the result is a mutable reference to the value that is in the map now.
With `*`, you can change that value:

```rust
let mut cups: HashMap<&str, u32> = HashMap::new();
for (drink, number) in [("tea", 2), ("milk", 1), ("tea", 3)] {
    *cups.entry(drink).or_insert(0) += number;
}
cups.get("tea"); // => Some(5)
```

This adds up the cups of each drink.
For a new drink, the entry starts with 0, and then the number is added.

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
let mut orders = HashMap::from([("Ada", "tea".to_string())]);
for name in ["Ada", "Bob"] {
    orders.entry(name).and_modify(|order| order.push_str(" and cake")).or_insert("cake".to_string());
}
orders.get("Ada"); // => Some("tea and cake")
orders.get("Bob"); // => Some("cake")
```

`|order| order.push_str(" and cake")` is a small function without a name.
Its parameter, between the bars, is a mutable reference to the value.
As before, a number needs a `*` to be changed.
