# Introduction

## Crates

A *crate* is a program or a library that is compiled as one unit.
Your solution to an exercise is one.
Many people publish theirs for others to use.

### Adding a crate

The file `Cargo.toml` lists the crates that your own one needs, its *dependencies*, with their versions:

```toml
[dependencies]
rand = "0.10"
```

Cargo, the tool that builds Rust programs, then downloads the crate and compiles it.
You can add the line by hand, or with the command `cargo add rand`.

In your code, the crate is like a module with its name.
You reach its items with a path such as `rand::rng`, or bring them in with `use`.

### Random numbers

The standard library has no random numbers.
The crate `rand` is what nearly everybody uses:

```rust,ignore
use rand::RngExt;

let mut rng = rand::rng();
let die = rng.random_range(1..=6);
let part = rng.random_range(0.0..1.0);
let coin = rng.random_bool(0.5);
```

- `rand::rng()` returns the generator, which has to be mutable.
- `random_range` takes a range, and returns one of its values.
  All of them are equally likely.
- `random_bool` returns `true` with the given probability.

A *trait* is a named group of methods that several types can have.
These methods belong to the trait `RngExt`, and can be used only if the trait has been brought in with `use`.

Two other traits have methods for slices and vectors:

```rust,ignore
use rand::seq::{IndexedRandom, SliceRandom};

let mut colors = ["red", "green", "blue"];
let color = colors.choose(&mut rng);
colors.shuffle(&mut rng);
```

- `choose`, from `IndexedRandom`, returns a reference to one of the values in an `Option`, since the slice may be empty.
- `shuffle`, from `SliceRandom`, puts the values into a random order.

### Reading the docs

The website [docs.rs][web-docs-rs] has the documentation of every published crate, in the same form as that of the standard library.
Make sure that you read about the version that you use.
Older versions of `rand` had other names for many of these functions, and most web pages still show those.

[web-docs-rs]: https://docs.rs/
