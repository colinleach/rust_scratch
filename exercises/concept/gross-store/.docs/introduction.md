# Introduction

## Hash Maps

A `HashMap` connects *keys* with *values*, as a dictionary connects words with their meanings.
Each key occurs only once.

The type names both: a `HashMap<String, u32>` has keys of type `String` and values of type `u32`.

`HashMap` has to be brought in with `use`, at the top of the file:

```rust
use std::collections::HashMap;

let mut ages: HashMap<String, u32> = HashMap::new();
ages.insert("Ada".to_string(), 36);
ages.insert("Bob".to_string(), 41);
ages.len(); // => 2
```

If the key is in the map already, `insert` replaces its value.

`HashMap::from` makes a map from an array of pairs:

```rust
let prices = HashMap::from([("tea", 3), ("cake", 5)]);
```

### Looking up a value

`get` takes a reference to a key, and returns an `Option`, since the key may not be there.
For keys of type `String`, a `&str` will do:

```rust
ages.get("Ada"); // => Some(36)
ages.get("Cyd"); // => None
ages.contains_key("Bob"); // => true
```

The value still belongs to the map, so `get` returns an `Option<&u32>`, with a reference in it.
`copied` turns it into an `Option<u32>`:

```rust
let age: u32 = ages.get("Cyd").copied().unwrap_or(0);
age; // => 0
```

### Removing

`remove` takes a key and its value out of the map, and returns the value as an `Option`:

```rust
ages.remove("Bob"); // => Some(41)
ages.remove("Bob"); // => None
```

### Going through a map

A `for` loop gives references to each key and its value:

```rust
let mut total = 0;
for (_, age) in &ages {
    total += age;
}
total; // => 36
```

If `ages` is a parameter of type `&HashMap<String, u32>`, it is a reference already, so write `in ages`.

**The order is random**, and may differ each time that the program runs.
If the order matters, put the results into a vector and sort it with `sort`.

`sort` changes the vector itself, and returns nothing:

```rust
let mut names = vec!["Bob", "Ada"];
names.sort();
names; // => ["Ada", "Bob"]
```
