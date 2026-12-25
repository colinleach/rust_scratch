# Introduction

## Structs

A `struct` groups several values into a type of your own.
Each value, called a *field*, has a name and a type:

```rust
struct Book {
    title: String,
    pages: u32,
}
```

The names of types are written in `CamelCase`.

### Creating a value

Give the name of the type, and a value for every field, in any order:

```rust
let book = Book {
    title: "Dune".to_string(),
    pages: 412,
};
```

If a variable has the same name as the field, the name alone is enough:

```rust
fn new_book(title: String, pages: u32) -> Book {
    Book { title, pages }
}
```

### Reading and changing fields

A dot and the name give a field.
This also works with a reference, without a `*`:

```rust
fn is_long(book: &Book) -> bool {
    book.pages > 500
}

let mut book = new_book("Dune".to_string(), 412);
is_long(&book); // => false
book.pages += 200;
book.pages; // => 612
```

To change a field, the variable has to be `mut`, or the reference has to be a `&mut Book`:

```rust
fn add_pages(book: &mut Book) {
    book.pages += 10;
}

let mut book = new_book("Dune".to_string(), 412);
add_pages(&mut book);
book.pages; // => 422
```

`..` takes the fields that are not named from another value of the same type, which moves them out of it:

```rust
let book = new_book("Dune".to_string(), 412);
let new_edition = Book { pages: 500, ..book };
new_edition.title; // => "Dune"
```

### Deriving abilities

A new type can do very little: it cannot be compared, cloned or shown.
`#[derive(...)]` above the definition adds such abilities:

| Name        | Allows                           |
| ----------- | -------------------------------- |
| `Debug`     | showing the value with `{:?}`    |
| `Clone`     | copying the value with `clone()` |
| `PartialEq` | comparing with `==` and `!=`     |

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

let start = Point { x: 1, y: 2 };
let end = start.clone();
start == end; // => true
println!("{start:?}"); // => Point { x: 1, y: 2 }
```

This works if all the fields have the same abilities.

### Visibility

`pub` in front of `struct` lets other code use the type, and `pub` in front of a field lets it use that field.
