# About

A *crate* is the unit that the compiler builds: a program or a library, with its tree of [modules][concept-modules].
The standard library is small, and much of what other languages have built in comes from crates that others have written.

## Dependencies

`Cargo.toml` names the crates that a program needs, its [*dependencies*][web-cargo]:

```toml
[dependencies]
rand = "0.10"
serde = { version = "1", features = ["derive"] }
```

- `cargo add rand` adds a line for the newest version.
- Many crates have optional parts, which are called *features*.
- `cargo tree` shows all the crates that are used, including the dependencies of your dependencies.

The crates come from the website [crates.io][ref-book-crates-io], on which anybody can publish.

## Versions

Versions follow the rules of [*semantic versioning*][web-semver].
In `1.4.2`, the first number changes when something no longer works as before, the second when something is added, and the third when something is repaired.

`"1.4.2"` in `Cargo.toml` does not mean this version only, but any [compatible one][web-cargo-dependencies], from 1.4.2 up to, but not including, 2.0.0.
While the first number is 0, the second takes its place: `"0.10"` allows 0.10.7, but not 0.11.0.

Cargo writes the versions that it has chosen into the file `Cargo.lock`, and keeps to them until you run `cargo update`.

## Choosing a crate

Each dependency is code that you do not control.
Before you add one, look at:

- its documentation;
- how many people use it;
- when it was last changed, although a small crate may simply be finished;
- its license;
- what it depends on itself.

Some crates that you will meet again and again:

| Crate                 | For                                           |
| --------------------- | --------------------------------------------- |
| `rand`                | random numbers                                |
| `regex`               | regular expressions                           |
| `serde`               | reading and writing data formats such as JSON |
| `chrono`, `time`      | dates and times                               |
| `itertools`           | more iterator methods                         |
| `anyhow`, `thiserror` | [errors][concept-error-propagation]           |
| `tokio`               | [async programs][concept-async]               |

On Exercism, only the crates in [this list][web-local-registry] are available, since the tests run without a connection to the internet.

## An example: `rand`

[`rand`][ref-crate-rand] makes random numbers:

```rust,ignore
use rand::RngExt;
use rand::seq::{IndexedRandom, SliceRandom};

let mut rng = rand::rng();
let die = rng.random_range(1..=6);
let part: f64 = rng.random();
let coin = rng.random_bool(0.5);

let mut colors = ["red", "green", "blue"];
let color = colors.choose(&mut rng);
colors.shuffle(&mut rng);
let two: Vec<&&str> = colors.sample(&mut rng, 2).collect();
```

- [`RngExt`][ref-crate-rand-rngext] has the methods for single values.
- [`IndexedRandom`][ref-crate-rand-indexed] picks values from a slice.
- [`SliceRandom`][ref-crate-rand-slice] changes the order of a slice.

All of these are [traits][concept-traits], so they have to be in scope.
If the compiler says that there is no such method, look for a missing `use`.

These names are those of version 0.10.
In older versions, `rand::rng()` was `thread_rng()`, and `random_range` was `gen_range`.
If an example from the web does not compile, compare the versions first.

A generator that starts from a fixed number, the *seed*, gives the same values each time.
This is useful for tests and for games:

```rust,ignore
use rand::{RngExt, SeedableRng, rngs::StdRng};

let mut rng = StdRng::seed_from_u64(42);
let die = rng.random_range(1..=6);
```

The [Rand Book][web-rand-book] explains much more.

[concept-async]: https://exercism.org/tracks/rust/concepts/async
[concept-error-propagation]: https://exercism.org/tracks/rust/concepts/error-propagation
[concept-modules]: https://exercism.org/tracks/rust/concepts/modules
[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[ref-book-crates-io]: https://doc.rust-lang.org/book/ch14-02-publishing-to-crates-io.html
[ref-crate-rand]: https://docs.rs/rand/0.10/rand/
[ref-crate-rand-indexed]: https://docs.rs/rand/0.10/rand/seq/trait.IndexedRandom.html
[ref-crate-rand-rngext]: https://docs.rs/rand/0.10/rand/trait.RngExt.html
[ref-crate-rand-slice]: https://docs.rs/rand/0.10/rand/seq/trait.SliceRandom.html
[web-cargo]: https://doc.rust-lang.org/cargo/guide/dependencies.html
[web-cargo-dependencies]: https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html
[web-local-registry]: https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[web-rand-book]: https://rust-random.github.io/book/
[web-semver]: https://semver.org/
