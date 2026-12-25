# Introduction

## Vectors

A *vector* holds any number of values, in order.
All of them have the same type, which is part of the vector's type: a `Vec<u32>` holds numbers of type `u32`.

### Creating a vector

`vec!` makes a vector from its values, and `Vec::new()` makes an empty one:

```rust
let scores = vec![7, 2, 9];
let no_scores: Vec<u32> = Vec::new();
```

### Getting values

Square brackets get the value at a position, which is also called its *index*.
Positions start with 0, and have the type `usize`:

```rust
let scores = vec![7, 2, 9];
scores[0]; // => 7
scores[2]; // => 9
scores.len(); // => 3
scores.is_empty(); // => false
```

There is no value at the position `scores.len()`, and asking for it stops the program with a panic.

### Changing a vector

A vector that is `mut` can change its values, and grow and shrink:

```rust
let mut scores = vec![7, 2, 9];
scores[1] = 3; // 7, 3, 9
scores.push(4); // 7, 3, 9, 4
scores.insert(1, 8); // 7, 8, 3, 9, 4
scores; // => [7, 8, 3, 9, 4]
```

`push` adds a value to the end, and `insert` puts one at the given position.
The values from that position on move up by one.

```rust
let mut scores = vec![7, 8, 3, 9, 4];
scores.pop();
scores.remove(1); // => 8
scores; // => [7, 3, 9]
```

`pop` removes the last value.
It also returns it, in a form that the later concept Options explains, and the semicolon throws that away.
`remove` removes the value at the given position, and returns it.

### Vectors as arguments

Like a `String`, a vector moves when it is passed to a function, so most functions borrow it.
There are three types to choose from:

| Type            | The function can           |
| --------------- | -------------------------- |
| `&[u32]`        | read the values            |
| `&mut [u32]`    | also replace values        |
| `&mut Vec<u32>` | also add and remove values |

`&[u32]` is called a *slice*, and relates to `Vec<u32>` as `&str` does to `String`.
You can also make one directly from its values, as in `&[7, 2, 9]`.
The call is the same as for any other reference:

```rust
fn add_bonus(scores: &mut Vec<u32>, bonus: u32) {
    scores.push(bonus);
}

fn first_score(scores: &[u32]) -> u32 {
    scores[0]
}

let mut scores = vec![7, 2];
add_bonus(&mut scores, 10);
scores; // => [7, 2, 10]
first_score(&scores); // => 7
```
