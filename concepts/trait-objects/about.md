# About

A [*trait object*][ref-book-trait-objects] is a value of which only a [trait][concept-traits] is known, and not the type.
Its type is written `dyn Animal`:

```rust
trait Animal {
    fn sound(&self) -> String;
}

struct Dog;

struct Cat;

impl Animal for Dog {
    fn sound(&self) -> String {
        "Woof".to_string()
    }
}

impl Animal for Cat {
    fn sound(&self) -> String {
        "Meow".to_string()
    }
}

let animals: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat)];
animals.iter().map(|animal| animal.sound()).collect::<Vec<_>>(); // => ["Woof", "Meow"]
```

The compiler does not know the size of a `dyn Animal`, so it is always behind a pointer:

| Type              | Meaning                                                          |
| ----------------- | ---------------------------------------------------------------- |
| `Box<dyn Animal>` | owns the value, in a [box][concept-boxes]                        |
| `&dyn Animal`     | borrows it                                                       |
| `&mut dyn Animal` | borrows it, and may change it                                    |
| `Rc<dyn Animal>`  | shares it, with [reference counting][concept-reference-counting] |

A reference to a `Dog` becomes a `&dyn Animal` by itself, where one is expected:

```rust
fn describe(animal: &dyn Animal) -> String {
    format!("It says {}", animal.sound())
}

describe(&Dog); // => "It says Woof"
describe(animals[1].as_ref()); // => "It says Meow"
```

Without a type, the compiler takes the first element of a vector as the model for the others:

```rust
let animals = vec![Box::new(Dog), Box::new(Cat)]; // Error: mismatched types
```

## How it works

The pointer has two parts: the address of the value, and the address of a table with the methods of its type.
A call looks up the method in this table while the program runs, which is called [*dynamic dispatch*][wiki-dynamic-dispatch].

With [generics][concept-generics], the compiler makes a version of the code for each type, and knows which method is called.
This is *static dispatch*.

## Generics or trait objects

|                        | `fn f(animal: &impl Animal)` | `fn f(animal: &dyn Animal)` |
| ---------------------- | ---------------------------- | --------------------------- |
| Type is chosen         | when the code is compiled    | when the program runs       |
| Calls                  | direct                       | through a table             |
| Size of the program    | one version for each type    | one version                 |
| Mixed types in a `Vec` | no                           | yes                         |

Use generics by default, and trait objects if the types are mixed, or known only at run time.

If you know all the types beforehand, an [enum][concept-enums] is often better than either.
A `match` then checks that you have thought of every variant.
With a trait, others can add new types without changing your code.

## Which traits can be used

A trait has to be [*dyn compatible*][ref-reference-dyn-compatible], which the reference describes in detail.
The most common obstacles are methods that return `Self`, and methods with type parameters:

```rust
trait Copyable {
    fn copy(&self) -> Self;
}

fn copy_all(items: &[Box<dyn Copyable>]) {} // Error: the trait `Copyable` is not dyn compatible
```

For this reason, there is no `dyn Clone`.

## Common trait objects

- `Box<dyn Error>` holds [any kind of error][concept-error-propagation].
  `?` converts other errors into it.
- `Box<dyn Fn(i32) -> i32>` holds any [closure][concept-closures] with this signature, so closures can go into a vector.

```rust
let steps: Vec<Box<dyn Fn(i32) -> i32>> = vec![Box::new(|n| n + 1), Box::new(|n| n * 10)];
steps.iter().fold(4, |n, step| step(n)); // => 50
```

## Getting the type back

A trait object does not tell you what type it has.
If you want to know, the trait probably lacks a method.
Add it, and let each type do what is right for it.

[concept-boxes]: https://exercism.org/tracks/rust/concepts/boxes
[concept-closures]: https://exercism.org/tracks/rust/concepts/closures
[concept-enums]: https://exercism.org/tracks/rust/concepts/enums
[concept-error-propagation]: https://exercism.org/tracks/rust/concepts/error-propagation
[concept-generics]: https://exercism.org/tracks/rust/concepts/generics
[concept-reference-counting]: https://exercism.org/tracks/rust/concepts/reference-counting
[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[ref-book-trait-objects]: https://doc.rust-lang.org/book/ch18-02-trait-objects.html
[ref-reference-dyn-compatible]: https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility
[wiki-dynamic-dispatch]: https://en.wikipedia.org/wiki/Dynamic_dispatch
