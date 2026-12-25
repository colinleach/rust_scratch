# Introduction

## Generics

Some code works in the same way for values of any type.
You have used such code already: a `Vec<u32>` and a `Vec<String>` share the same methods, and so do all options.
Code of this kind is called *generic*.

### Generic functions

A *type parameter* stands for a type that is chosen when the function is called.
It is announced between `<` and `>` after the name, and can then be used like any type:

```rust
fn swap<A, B>(pair: (A, B)) -> (B, A) {
    (pair.1, pair.0)
}

swap((1, "one")); // => ("one", 1)
swap((true, 2.5)); // => (2.5, true)
```

The names are mostly single capital letters.
If there is only one, it is usually `T`.

The compiler works out the types from the arguments.

### Generic structs

A struct can have type parameters, too:

```rust
struct Parcel<T> {
    address: String,
    content: T,
}

let parcel = Parcel { address: "Oslo".to_string(), content: 42 };
```

`parcel` is a `Parcel<i32>`, and a parcel with some text in it is a `Parcel<String>`.
These are two different types.

### Methods

For a generic type, `impl` has to announce the type parameter as well:

```rust
impl<T> Parcel<T> {
    fn new(address: &str, content: T) -> Self {
        Self { address: address.to_string(), content }
    }

    fn content(&self) -> &T {
        &self.content
    }

    fn unpack(self) -> T {
        self.content
    }

    fn replace<U>(self, content: U) -> Parcel<U> {
        Parcel { address: self.address, content }
    }
}

let parcel = Parcel::new("Oslo", 42);
parcel.content(); // => 42
let parcel = parcel.replace("a book".to_string());
parcel.unpack(); // => "a book"
```

A method can have type parameters of its own, like the `U` of `replace`.

### What you can do with a `T`

Generic code knows nothing about the type `T`.
It can store a value of this type, move it, return it, or lend it with `&`.
It cannot compare, copy, add or print it, since that would not work for every type.
