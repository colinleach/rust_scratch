# About

Functions that belong to a type go into an [`impl` block][ref-book-methods] for this type:

```rust
#[derive(Debug)]
struct Jar {
    cookies: u32,
}

impl Jar {
    fn new(cookies: u32) -> Self {
        Self { cookies }
    }

    fn is_empty(&self) -> bool {
        self.cookies == 0
    }

    fn eat(&mut self) {
        if !self.is_empty() {
            self.cookies -= 1;
        }
    }
}
```

This works for structs and for [enums][concept-enums].
Data and functions are kept apart: the `struct` has only the fields, and a type can have any number of `impl` blocks.

There are no classes and no inheritance in Rust.
[Traits][concept-traits] let several types share methods.

`Self`, with a capital letter, is short for the name of the type.

## Methods

A function whose first parameter is `self` is a [*method*][ref-reference-methods], and is called with a dot:

```rust
let mut jar = Jar::new(2);
jar.eat();
jar.is_empty(); // => false
```

Inside the method, `self` is always written out: `self.cookies`, never `cookies` alone.

### Three forms of `self`

| Parameter   | Short for         | The method can                              |
| ----------- | ----------------- | ------------------------------------------- |
| `&self`     | `self: &Self`     | read the value                              |
| `&mut self` | `self: &mut Self` | also change it                              |
| `self`      | `self: Self`      | take the value, which moves into the method |

Most methods take `&self`.
The rules of [borrowing][concept-references] are the same as for any parameter:

```rust
let jar = Jar::new(2);
jar.eat(); // Error: cannot borrow `jar` as mutable, as it is not declared as mutable
```

A method with `self` ends the life of the old value:

```rust
impl Jar {
    fn empty(self) -> u32 {
        self.cookies
    }
}

let jar = Jar::new(2);
jar.empty(); // => 2
jar.is_empty(); // Error: borrow of moved value: `jar`
```

This is useful when the value is turned into something else, or must not be used again.

### The dot

The dot adds the `&`, `&mut` or `*` that the method needs.
So `jar.eat()` does the same as `Jar::eat(&mut jar)`, and it also works if `jar` is a reference.

## Associated functions

All the functions in an `impl` block are called [*associated functions*][ref-book-associated].
Those without `self` are called with the name of the type and `::`.
`String::new()`, which makes an empty string, is one of them.

They mostly create values.
Rust has no special constructors: `new` is an ordinary function with a name that everybody expects.
If there are several ways to create a value, use other names:

```rust
impl Jar {
    fn full() -> Self {
        Self::new(20)
    }
}

Jar::full(); // => Jar { cookies: 20 }
```

Constants can belong to a type as well, such as `u32::MAX`:

```rust
impl Jar {
    const SIZE: u32 = 20;
}

Jar::SIZE; // => 20
```

## Chaining

If a method takes and returns the value, calls can be chained:

```rust
#[derive(Debug, Default)]
struct Cake {
    layers: u32,
    icing: bool,
}

impl Cake {
    fn layers(mut self, layers: u32) -> Self {
        self.layers = layers;
        self
    }

    fn with_icing(mut self) -> Self {
        self.icing = true;
        self
    }
}

Cake::default().layers(3).with_icing(); // => Cake { layers: 3, icing: true }
```

This is called the *builder pattern*.
It takes the place of optional and named arguments, which Rust does not have.

A method and a field can have the same name, since the parentheses tell them apart.

## Hiding the fields

Fields and methods without `pub` can only be used in the same [module][concept-modules].
If all the fields of a type are private, its methods are the only way to change it, and they can make sure that its value always makes sense.
A jar can then never lose more cookies than it has.

A method that only returns a field has the name of the field: `cookies()`, not `get_cookies()`.

[concept-enums]: https://exercism.org/tracks/rust/concepts/enums
[concept-modules]: https://exercism.org/tracks/rust/concepts/modules
[concept-references]: https://exercism.org/tracks/rust/concepts/references
[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[ref-book-associated]: https://doc.rust-lang.org/book/ch05-03-method-syntax.html#associated-functions
[ref-book-methods]: https://doc.rust-lang.org/book/ch05-03-method-syntax.html
[ref-reference-methods]: https://doc.rust-lang.org/reference/items/associated-items.html#methods
