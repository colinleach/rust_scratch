# About

A [*module*][ref-book-modules] groups functions, types, constants and other modules under a name, and decides which of them can be used from outside.

```rust
mod kitchen {
    pub fn cook(dish: &str) -> String {
        format!("{dish} with {}", side_dish())
    }

    fn side_dish() -> String {
        "rice".to_string()
    }
}

kitchen::cook("curry"); // => "curry with rice"
```

## Visibility

Everything is *private* by default, which means that it can be used in its own module, and in the modules inside of it.
`pub` makes it public:

```rust
kitchen::side_dish(); // Error: function `side_dish` is private
```

| Marked with  | Can be used                                      |
| ------------ | ------------------------------------------------ |
| nothing      | in this module and the modules inside of it      |
| `pub(super)` | in the module around it, too                     |
| `pub(crate)` | everywhere in this crate                         |
| `pub`        | everywhere that the module itself can be reached |

What is private can be changed later, without breaking the code of others.
So start with private, and add `pub` where it is needed.

### Structs and enums

Each field of a [struct][concept-structs] has a visibility of its own, while the variants of a public [enum][concept-enums] are always public.

A struct with a private field can only be created inside its module.
Others have to use a function such as `new`, which can check the values:

```rust
mod clock {
    #[derive(Debug)]
    pub struct Hour {
        value: u32,
    }

    impl Hour {
        pub fn new(value: u32) -> Self {
            Self { value: value % 24 }
        }
    }
}

clock::Hour::new(25); // => Hour { value: 1 }
```

```rust
clock::Hour { value: 25 }; // Error: field `value` of struct `Hour` is private
```

Nobody can make an hour that is not valid, so no other code has to check it.

## Paths

A [path][ref-book-paths] leads to an item, much like the path of a file:

- `kitchen::cook` starts at the current module;
- `super::cook` starts at the module around it;
- `crate::kitchen::cook` starts at the outermost module, the root of the crate;
- `std::fmt::Debug` starts with the name of another crate.

```rust
mod shop {
    fn discount() -> u32 {
        5
    }

    pub mod online {
        pub fn price() -> u32 {
            20 - super::discount()
        }
    }
}

shop::online::price(); // => 15
```

## `use`

[`use`][ref-book-use] brings names into the current module:

```rust
use std::collections::{BTreeMap, HashSet};
use std::fmt::Result as FmtResult;
```

- Braces bring in several names from one place.
- `as` gives a new name, for instance if two modules have the same one.
- `use kitchen::*;` brings in everything that is public.
  It is common for [tests][concept-testing], but elsewhere it hides where a name comes from.

A `use` counts only for the module in which it is written.
So an inner module needs its own.

It is usual to bring in types by their name, but for functions only their module, so that a call such as `mem::swap` shows where the function is from.

### Re-exports

`pub use` also makes the name available to others, as if it was defined here:

```rust
mod library {
    mod shelves {
        pub fn find(title: &str) -> String {
            format!("{title} is on shelf 3")
        }
    }

    pub use shelves::find;
}

library::find("Emma"); // => "Emma is on shelf 3"
```

The module `shelves` stays private, and can be reorganized at any time.

## Files

Larger programs have [one file for each module][ref-book-files].
With `mod kitchen;`, ending with a semicolon, the compiler looks for the module in `src/kitchen.rs` or `src/kitchen/mod.rs`:

```text
src/
├── lib.rs           contains `mod kitchen;`
├── kitchen.rs       contains `pub mod oven;`
└── kitchen/
    └── oven.rs
```

Each file is named in one `mod` only.
Other modules reach it with `use`.

The tree of modules belongs to a *crate*, which is what the compiler builds at one time.
Its root is `src/main.rs` for a program, and `src/lib.rs` for a library.
The [Crates concept][concept-crates] shows how to use the crates of others.

## A whole program

The exercises on this track are libraries, but a program of your own needs a function `main`.
`cargo new hello` makes a directory `hello` with a small program in `src/main.rs`, and `cargo run` compiles and starts it.
This one asks for a name:

```rust
use std::io;

fn main() {
    println!("What is your name?");
    let mut name = String::new();
    io::stdin().read_line(&mut name).expect("some text to read");
    println!("Hello, {}!", name.trim());
}
```

[`read_line`][ref-std-read-line] adds the line to the end of a string, with its line break, and returns a [`Result`][concept-results].

On Exercism, a solution is mostly a single file, and modules can be written in it.

[concept-crates]: https://exercism.org/tracks/rust/concepts/crates
[concept-enums]: https://exercism.org/tracks/rust/concepts/enums
[concept-results]: https://exercism.org/tracks/rust/concepts/results
[concept-structs]: https://exercism.org/tracks/rust/concepts/structs
[concept-testing]: https://exercism.org/tracks/rust/concepts/testing
[ref-book-files]: https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html
[ref-book-modules]: https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html
[ref-book-paths]: https://doc.rust-lang.org/book/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html
[ref-book-use]: https://doc.rust-lang.org/book/ch07-04-bringing-paths-into-scope-with-the-use-keyword.html
[ref-std-read-line]: https://doc.rust-lang.org/std/io/struct.Stdin.html#method.read_line
