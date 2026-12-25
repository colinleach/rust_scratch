# About

A [*vector*][ref-book-vectors] holds any number of values of one type, in order.
Its type is `Vec<T>`, where `T` stands for the type of the values, such as `Vec<u32>` or `Vec<String>`.

## Creating a vector

```rust
let scores = vec![7, 2, 9];
let zeros = vec![0; 4];
zeros; // => [0, 0, 0, 0]
```

`vec![value; count]` repeats a value.
`Vec::new()` makes an empty vector.
The compiler works out the type from what is added later, or needs an annotation:

```rust
let mut names = Vec::new();
names.push("Ada");
names; // => ["Ada"]
```

```rust
let names = Vec::new(); // Error: type annotations needed for `Vec<_>`
```

## Getting values

Square brackets get the value at a position, its *index*.
Positions start with 0, and have the type `usize`, so convert other types with `as`:

```rust
let scores = vec![7, 2, 9];
scores[0]; // => 7
let position: u32 = 2;
scores[position as usize]; // => 9
```

A position past the end is a panic:

```rust
let scores = vec![7, 2, 9];
scores[3]; // Panics: index out of bounds: the len is 3 but the index is 3
```

If the position may be wrong, `get` returns an [Option][concept-options] instead.
Unlike Python, Rust has no negative positions: the last value is `scores[scores.len() - 1]`.
On an empty vector, that subtraction is a panic.

### Values that are not `Copy`

A value cannot be moved out of a vector by its position, since that would leave a hole:

```rust
let names = vec!["Ada".to_string(), "Bob".to_string()];
let first = names[0]; // Error: cannot move out of index of `Vec<String>`
```

Borrow it with `&names[0]`, clone it, or `remove` it.

## Changing a vector

```rust
let mut scores = vec![7, 2, 9];
scores[1] = 3; // 7, 3, 9
scores.push(4); // 7, 3, 9, 4
scores.insert(1, 8); // 7, 8, 3, 9, 4
scores.remove(2); // => 3
scores.pop(); // => Some(4)
scores; // => [7, 8, 9]
```

- `push` and `pop` work at the end, and are fast.
- `insert` and `remove` have to move all the values that come after, which takes time in a long vector.
  A [`VecDeque`][ref-std-vecdeque] is fast at both ends.
- `pop` returns an [Option][concept-options], since the vector may be empty.
  `remove` panics if there is no such position.

More methods from the [documentation][ref-std-vec]:

```rust
let mut scores = vec![7, 2, 9, 2];
scores.extend([5, 5]);
scores; // => [7, 2, 9, 2, 5, 5]
scores.sort();
scores; // => [2, 2, 5, 5, 7, 9]
scores.dedup();
scores; // => [2, 5, 7, 9]
scores.truncate(2);
scores; // => [2, 5]
scores.clear();
scores.is_empty(); // => true
```

A vector of `f64` cannot be sorted this way, as the [Ordering concept][concept-ordering] explains.

`==` compares two vectors value by value, and `clone` copies a vector and all its values.

## Vectors as arguments

A vector is not `Copy`, so it moves when it is passed to a function.
Most functions borrow it instead:

| Type            | The function can           |
| --------------- | -------------------------- |
| `&[u32]`        | read the values            |
| `&mut [u32]`    | also replace values        |
| `&mut Vec<u32>` | also add and remove values |

`&[u32]` is a [slice][concept-slices], which relates to `Vec<u32>` as `&str` does to `String`.
`&Vec<u32>` also works, but can do no more than the slice, and accepts less, so [`clippy`][web-clippy] warns about it.

### Borrowing and growing

While a reference to one of its values is in use, a vector cannot change:

```rust
let mut scores = vec![7, 2, 9];
let best = &scores[2];
scores.push(4); // Error: cannot borrow `scores` as mutable because it is also borrowed as immutable
println!("{best}");
```

A vector that grows may have to move its values to another place in memory, and `best` would then point to nothing.

## Going through a vector

A `for` loop goes through the values.
With a reference, the vector can still be used afterwards:

```rust
let scores = vec![7, 2, 9];
let mut total = 0;
for score in &scores {
    total += score;
}
total; // => 18
```

`for score in scores` would take the vector, and give each value away.
The [Slices concept][concept-slices] has more about such loops.

## Arrays

An [*array*][ref-std-array] has a fixed number of values, which is part of its type:

```rust
let primes: [u32; 3] = [2, 3, 5];
primes[0]; // => 2
```

Arrays are `Copy` if their values are.
Their values are stored directly in the variable, not in a separate piece of memory as with a vector.
Use one if the number of values is known when you write the program, as for the days of the week, and a vector otherwise.

A constant position past the end of an array is a compile error, not a panic.

## Capacity

A vector asks for more memory than it needs, so that it does not have to move its values with each `push`.
If you know how many values will come, `Vec::with_capacity(1000)` reserves the memory at once.

[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-ordering]: https://exercism.org/tracks/rust/concepts/ordering
[concept-slices]: https://exercism.org/tracks/rust/concepts/slices
[ref-book-vectors]: https://doc.rust-lang.org/book/ch08-01-vectors.html
[ref-std-array]: https://doc.rust-lang.org/std/primitive.array.html
[ref-std-vec]: https://doc.rust-lang.org/std/vec/struct.Vec.html
[ref-std-vecdeque]: https://doc.rust-lang.org/std/collections/struct.VecDeque.html
[web-clippy]: https://doc.rust-lang.org/clippy/
