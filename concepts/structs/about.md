# About

A [`struct`][ref-book-structs] groups several values into a type of your own.
Each value, called a *field*, has a name and a type:

```rust
struct Book {
    title: String,
    pages: u32,
}
```

Compared with a [tuple][concept-tuples], the names say what each value means, and `Book` cannot be confused with another type that has the same parts.

The names of types are written in `CamelCase`, and those of fields in `snake_case`.

## Creating a value

```rust
fn new_book(title: String, pages: u32) -> Book {
    Book { title, pages }
}

let book = new_book("Dune".to_string(), 412);
book.pages; // => 412
```

Every field needs a value: there are no defaults, and no `null`.
`title` alone is short for `title: title`.

## Changing fields

If a variable is `mut`, all its fields can change.
A single field cannot be marked as `mut`:

```rust
let mut book = new_book("Dune".to_string(), 412);
book.pages += 200;
book.pages; // => 612
```

```rust
let book = new_book("Dune".to_string(), 412);
book.pages = 500; // Error: cannot assign to `book.pages`, as `book` is not declared as mutable
```

A field can also be changed through a `&mut Book`.
Neither reading nor changing needs a `*`, since the dot follows references by itself.

### Update syntax

`..` takes the fields that are not named [from another value][ref-book-update]:

```rust
let book = new_book("Dune".to_string(), 412);
let new_edition = Book { pages: 500, ..book };
new_edition.title; // => "Dune"
```

Fields that are not `Copy`, such as the title here, [move][concept-ownership] out of the old value, which then cannot be used as a whole.
Write `..book.clone()` to keep it.

## Ownership

A struct owns its fields, so a `Book` with a `String` in it is complete by itself.
A field can also be a reference, but then the struct needs a [lifetime][concept-lifetimes].
Until you have learned about them, use `String` rather than `&str` in structs.

Passing a struct to a function moves it, as with any type that is not `Copy`.
Take a `&Book` to read it, and a `&mut Book` to change it.

A field can be moved out of a struct that you own, but not out of a reference:

```rust
fn take_title(book: &Book) -> String {
    book.title // Error: cannot move out of `book.title` which is behind a shared reference
}
```

## Deriving abilities

A new type can do very little:

```rust
let book = new_book("Dune".to_string(), 412);
println!("{book:?}"); // Error: `Book` doesn't implement `Debug`
```

[`#[derive(...)]`][ref-book-derive] above the definition lets the compiler write the code for some common abilities:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

let start = Point { x: 1, y: 2 };
let end = Point { x: 5, ..start.clone() };
start == end; // => false
println!("{end:?}"); // => Point { x: 5, y: 2 }
println!("{end:#?}");
// => Point {
// =>     x: 5,
// =>     y: 2,
// => }
```

`{:#?}` spreads the value over several lines.

| Name        | Allows                                                    |
| ----------- | --------------------------------------------------------- |
| `Debug`     | showing the value with `{:?}`                             |
| `Clone`     | copying the value with `clone()`                          |
| `Copy`      | copying it silently, if all fields are `Copy`             |
| `PartialEq` | comparing with `==` and `!=`                              |
| `Default`   | making a value with `Default::default()`, such as 0 or "" |

These names are [traits][concept-traits], and the Rust book has a [list][ref-book-derivable] of those that can be derived.
Every field must have the ability, too.

It is usual to derive at least `Debug` for each type, since it helps to find mistakes.

`{}` cannot be derived, since only you know how the value should look to a user.
The [Traits concept][concept-traits] shows how to define it.

## Destructuring

A pattern can take a struct apart, and `..` leaves out the fields that you do not need:

```rust
let Point { x, y } = Point { x: 1, y: 2 };
x + y; // => 3

fn describe(point: &Point) -> &'static str {
    match point {
        Point { x: 0, y: 0 } => "the origin",
        Point { x: 0, .. } => "on the y-axis",
        _ => "somewhere else",
    }
}

describe(&Point { x: 0, y: 7 }); // => "on the y-axis"
```

## Tuple structs

The fields of a [*tuple struct*][ref-book-tuple-structs] have positions instead of names:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(f64);

let height = Meters(1.8);
height.0; // => 1.8
```

With a single field, this makes a new type out of an old one.
`Meters` and `Feet` can then not be mixed up, though both are numbers inside.

A struct can also have no fields at all, as in `struct Marker;`.

## Visibility

Outside its [module][concept-modules], a struct can be used only if it is `pub`, and a field only if it is `pub` as well.
A struct with private fields can be created only by the functions of its module, which can make sure that its values make sense.

[concept-lifetimes]: https://exercism.org/tracks/rust/concepts/lifetimes
[concept-modules]: https://exercism.org/tracks/rust/concepts/modules
[concept-ownership]: https://exercism.org/tracks/rust/concepts/ownership
[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[concept-tuples]: https://exercism.org/tracks/rust/concepts/tuples
[ref-book-derivable]: https://doc.rust-lang.org/book/appendix-03-derivable-traits.html
[ref-book-derive]: https://doc.rust-lang.org/book/ch05-02-example-structs.html#adding-functionality-with-derived-traits
[ref-book-structs]: https://doc.rust-lang.org/book/ch05-01-defining-structs.html
[ref-book-tuple-structs]: https://doc.rust-lang.org/book/ch05-01-defining-structs.html#creating-different-types-with-tuple-structs
[ref-book-update]: https://doc.rust-lang.org/book/ch05-01-defining-structs.html#creating-instances-with-struct-update-syntax
