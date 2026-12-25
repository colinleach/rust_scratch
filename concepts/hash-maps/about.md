# About

A [`HashMap`][ref-book-hash-maps] connects *keys* with *values*.
Other languages call this a dictionary, an associative array or an object.

A map finds the value for a key very fast, however many there are, since it calculates the place of the value from the key.
This is called [hashing][wiki-hash-table].

## Creating a map

`HashMap` is not available by itself, but has to be brought in with `use`:

```rust
use std::collections::HashMap;

let mut ages: HashMap<String, u32> = HashMap::new();
ages.insert("Ada".to_string(), 36);
ages.insert("Bob".to_string(), 41);
ages.len(); // => 2
```

`HashMap::from` makes a map from an array of pairs, and [`collect`][concept-iterators] from an iterator of pairs:

```rust
let prices = HashMap::from([("tea", 3), ("cake", 5)]);
let lengths: HashMap<&str, usize> = ["tea", "cake"].iter().map(|&word| (word, word.len())).collect();
lengths["cake"]; // => 4
```

All the keys have the same type, and so have all the values.

A map [owns][concept-ownership] its keys and values, so a `String` moves into it.

## Looking up a value

```rust
ages.get("Ada"); // => Some(36)
ages.get("Cyd"); // => None
ages.contains_key("Bob"); // => true
```

`get` takes a reference to a key.
If the keys are of type `String`, that can be a `&str`, so there is no need to make a `String` for the search.

The result is an [Option][concept-options] with a reference in it, since the value stays in the map.
[`copied`][ref-std-copied] copies a simple value such as a number, and `cloned` clones any other:

```rust
ages.get("Cyd").copied().unwrap_or(0); // => 0
```

Square brackets give the value itself, but panic if the key is missing:

```rust
ages["Ada"]; // => 36
```

```rust
let ages: HashMap<&str, u32> = HashMap::new();
ages["Ada"]; // Panics: no entry found for key
```

They cannot be used to add or change a value.

## Changing a map

[`insert`][ref-std-hash-map-insert] adds a key with its value, or replaces the value of a key that is there already.
It returns the old value, if there was one:

```rust
ages.insert("Bob".to_string(), 42); // => Some(41)
ages.insert("Cyd".to_string(), 29); // => None
```

`get_mut` gives a mutable reference to a value:

```rust
if let Some(age) = ages.get_mut("Cyd") {
    *age += 1;
}
ages["Cyd"]; // => 30
```

To change a value or add it if it is missing, use `entry`, which has [a concept of its own][concept-entry-api].

[`remove`][ref-std-hash-map-remove] returns the value that it has taken out:

```rust
ages.remove("Cyd"); // => Some(30)
ages.remove("Cyd"); // => None
```

## Going through a map

A `for` loop gives references to each key and its value.
With `&mut ages`, the values can be changed, but not the keys:

```rust
for (_, age) in &mut ages {
    *age += 1;
}
ages["Ada"]; // => 37
```

`keys` and `values` give only one of the two:

```rust
let mut names: Vec<&String> = ages.keys().collect();
names.sort();
names; // => ["Ada", "Bob"]
```

**The order is random**, and may differ each time that the program runs.
Rust does this on purpose, so that nobody can slow a program down with keys that are chosen to collide.

If the order matters, sort the results, or use a [`BTreeMap`][ref-std-btree-map].
It has the same methods, and keeps its keys sorted:

```rust
use std::collections::BTreeMap;

let mut scores = BTreeMap::new();
scores.insert("Bob", 2);
scores.insert("Ada", 5);
scores; // => {"Ada": 5, "Bob": 2}
```

It is a little slower with many keys.

## What can be a key

The type of a key needs the traits `Eq` and `Hash`.
Numbers, `char`, `bool`, strings, and tuples and vectors of these have them.
`f64` does not, because of `NaN`.

Your own types can be keys if you derive the traits:

```rust
#[derive(Debug, PartialEq, Eq, Hash)]
struct Square {
    file: char,
    rank: u32,
}

let mut board = HashMap::new();
board.insert(Square { file: 'e', rank: 1 }, "king");
board.get(&Square { file: 'e', rank: 1 }); // => Some("king")
```

Two maps are equal if they have the same keys with the same values.

[concept-entry-api]: https://exercism.org/tracks/rust/concepts/entry-api
[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-ownership]: https://exercism.org/tracks/rust/concepts/ownership
[ref-book-hash-maps]: https://doc.rust-lang.org/book/ch08-03-hash-maps.html
[ref-std-btree-map]: https://doc.rust-lang.org/std/collections/struct.BTreeMap.html
[ref-std-copied]: https://doc.rust-lang.org/std/option/enum.Option.html#method.copied
[ref-std-hash-map-insert]: https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.insert
[ref-std-hash-map-remove]: https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.remove
[wiki-hash-table]: https://en.wikipedia.org/wiki/Hash_table
