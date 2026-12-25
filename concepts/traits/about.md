# About

A [*trait*][ref-book-traits] names what several types have in common.
It is similar to an interface in Java or Go, or a type class in Haskell.

```rust
trait Animal {
    fn name(&self) -> String;

    fn sound(&self) -> String;
}

struct Dog;

impl Animal for Dog {
    fn name(&self) -> String {
        "dog".to_string()
    }

    fn sound(&self) -> String {
        "Woof!".to_string()
    }
}

Dog.sound(); // => "Woof!"
```

A type has a trait only if there is an `impl` block that says so.
It is not enough for a type to have methods with the right names, as it is in Go.

The block has to define every method without a default, and cannot have any others:

```rust
struct Fish;

impl Animal for Fish { // Error: not all trait items implemented, missing: `sound`
    fn name(&self) -> String {
        "fish".to_string()
    }
}
```

To use the methods of a trait, it has to be in scope.
If it is defined elsewhere, bring it in with `use`.

## Default methods

A method in a trait can have a [body][ref-book-default], for types that do not define it themselves:

```rust
trait Greeting {
    fn name(&self) -> String;

    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Cat;

impl Greeting for Cat {
    fn name(&self) -> String {
        "cat".to_string()
    }
}

Cat.greet(); // => "Hello, cat!"
```

A default can call the other methods of the trait.
The trait `Iterator` needs only one method, and has more than seventy defaults.

## Trait bounds

There are three ways to write a function for all types with a [trait][ref-book-bounds]:

```rust
fn describe(animal: &impl Animal) -> String {
    format!("The {} says: {}", animal.name(), animal.sound())
}

fn describe_both<T: Animal>(first: &T, second: &T) -> String {
    format!("{} {}", describe(first), describe(second))
}

fn describe_all<T>(animals: &[T]) -> Vec<String>
where
    T: Animal,
{
    animals.iter().map(|animal| describe(animal)).collect()
}

describe_all(&[Dog, Dog]).len(); // => 2
```

- `impl Animal` is the shortest.
- `T: Animal` is needed if the type occurs more than once.
  In `describe_both`, both animals have the same type.
- `where` is easier to read if there are several bounds.

`+` asks for more than one trait:

```rust
use std::fmt::Debug;

fn show_larger<T: PartialOrd + Debug>(a: T, b: T) -> String {
    if a > b { format!("{a:?}") } else { format!("{b:?}") }
}

show_larger(3, 7); // => "7"
```

The bounds are a contract: the function can use only what they promise, and the caller has to keep the promise:

```rust
fn describe(animal: &impl Animal) -> String {
    animal.sound()
}

describe(&5); // Error: the trait bound `{integer}: Animal` is not satisfied
```

As with all [generics][concept-generics], the compiler makes a version of the function for each type, so there is no cost at run time.

### Returning `impl Trait`

A function can return "some type with this trait", without naming it:

```rust
fn even_numbers(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|n| n % 2 == 0)
}

even_numbers(10).count(); // => 5
```

It has to be the same type in every case.
For a mixture of types, use a [trait object][concept-trait-objects].

## Implementing for many types at once

An `impl` block can be generic, with or without bounds:

```rust
struct Baby<T> {
    parent: T,
}

impl<T: Animal> Animal for Baby<T> {
    fn name(&self) -> String {
        format!("baby {}", self.parent.name())
    }

    fn sound(&self) -> String {
        self.parent.sound().to_lowercase()
    }
}

Baby { parent: Dog }.name(); // => "baby dog"
```

You can also implement your own trait for types that you did not write, such as `u32` or `String`:

```rust
trait Doubled {
    fn doubled(&self) -> Self;
}

impl Doubled for u32 {
    fn doubled(&self) -> Self {
        self * 2
    }
}

21_u32.doubled(); // => 42
```

But [either the trait or the type has to be yours][ref-reference-orphan].
You cannot implement a trait of the standard library for a type of the standard library, since two crates might do it differently.
A type of your own between the `<` and `>` of the trait counts as well, as in `impl From<Celsius> for f64`.

## `Drop`

The trait [`Drop`][ref-std-drop] has a method that Rust calls when a value is [dropped][concept-ownership]:

```rust
struct Guest;

impl Drop for Guest {
    fn drop(&mut self) {
        println!("goodbye");
    }
}

{
    let guest = Guest;
    println!("welcome");
}
// => welcome
// => goodbye
```

This is how files are closed, and locks are released.
You need it only for types that have something to clean up.

## More in a trait

Besides methods, a trait can have:

- functions without `self`, such as `fn new() -> Self`;
- constants;
- *associated types*, such as the `Item` of an [iterator][concept-implementing-iterators].

A trait can require another one: `trait Pet: Animal` can only be implemented for types that are an `Animal`.

## Traits of the standard library

Much of Rust is built on traits:

| Trait                                 | What it allows                                               |
| ------------------------------------- | ------------------------------------------------------------ |
| `Debug`, [`Display`][ref-std-display] | showing a value with `{:?}` and `{}`                         |
| `Clone`, `Copy`                       | copying a value                                              |
| `PartialEq`, `PartialOrd`, `Ord`      | [comparing and sorting][concept-ordering]                    |
| `Default`                             | making a default value                                       |
| `Add`, `Mul` and others               | [operators][concept-operator-overloading]                    |
| `From`, `TryFrom`, `FromStr`          | [conversions][concept-conversions]                           |
| `Iterator`                            | [loops and iterator methods][concept-implementing-iterators] |

Some of them can be [derived][concept-structs], and all can be implemented by hand:

```rust
use std::fmt;

impl fmt::Display for Dog {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "a good dog")
    }
}

println!("{Dog}"); // => a good dog
```

[concept-conversions]: https://exercism.org/tracks/rust/concepts/conversions
[concept-generics]: https://exercism.org/tracks/rust/concepts/generics
[concept-implementing-iterators]: https://exercism.org/tracks/rust/concepts/implementing-iterators
[concept-operator-overloading]: https://exercism.org/tracks/rust/concepts/operator-overloading
[concept-ordering]: https://exercism.org/tracks/rust/concepts/ordering
[concept-ownership]: https://exercism.org/tracks/rust/concepts/ownership
[concept-structs]: https://exercism.org/tracks/rust/concepts/structs
[concept-trait-objects]: https://exercism.org/tracks/rust/concepts/trait-objects
[ref-book-bounds]: https://doc.rust-lang.org/book/ch10-02-traits.html#using-traits-as-parameters
[ref-book-default]: https://doc.rust-lang.org/book/ch10-02-traits.html#using-default-implementations
[ref-book-traits]: https://doc.rust-lang.org/book/ch10-02-traits.html
[ref-reference-orphan]: https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
[ref-std-display]: https://doc.rust-lang.org/std/fmt/trait.Display.html
[ref-std-drop]: https://doc.rust-lang.org/std/ops/trait.Drop.html
