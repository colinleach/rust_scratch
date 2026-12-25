# About

[*Generic*][ref-book-generics] code works for many types, without being written several times.
`Vec<T>`, `Option<T>` and `HashMap<K, V>` are generic types from the standard library.

## Functions

A *type parameter* is announced between `<` and `>` after the name of the function:

```rust
fn swap<A, B>(pair: (A, B)) -> (B, A) {
    (pair.1, pair.0)
}

swap((1, "one")); // => ("one", 1)
```

The compiler works out the types from the arguments, or from the way in which the result is used.
If neither tells, name the type yourself, between `::<` and `>`:

```rust
fn nothing<T>() -> Option<T> {
    None
}

nothing::<u32>(); // => None
let missing: Option<String> = nothing();
```

The same notation is used in `parse::<u32>()`, from the [Results concept][concept-results], and `collect::<Vec<_>>()`, from the [Iterators concept][concept-iterators].

## Types

Structs and enums can have type parameters:

```rust
struct Parcel<T> {
    address: String,
    content: T,
}

#[derive(Debug)]
enum Either<L, R> {
    Left(L),
    Right(R),
}

let choices: [Either<u32, &str>; 2] = [Either::Left(1), Either::Right("two")];
choices; // => [Left(1), Right("two")]
```

`Option` and `Result` are ordinary enums of this kind.

Every parameter has to be used in the type, or the compiler complains.

## Methods

The parameter after `impl` announces the name, and the one after the type uses it:

```rust
impl<T> Parcel<T> {
    fn new(address: &str, content: T) -> Self {
        Self { address: address.to_string(), content }
    }

    fn replace<U>(self, content: U) -> Parcel<U> {
        Parcel { address: self.address, content }
    }
}

let parcel = Parcel::new("Oslo", 42).replace("a book");
parcel.content; // => "a book"
```

An `impl` block can also be for one special type.
The method then exists only there:

```rust
impl Parcel<String> {
    fn is_empty(&self) -> bool {
        self.content.is_empty()
    }
}

Parcel::new("Oslo", String::new()).is_empty(); // => true
```

```rust
Parcel::new("Oslo", 42).is_empty(); // Error: no method named `is_empty` found for struct `Parcel<{integer}>`
```

## What you can do with a `T`

Generic code has to work for every type that `T` could be, so it can only do what all types allow: store, move, return and borrow the value.

```rust
fn is_same<T>(a: T, b: T) -> bool {
    a == b // Error: binary operation `==` cannot be applied to type `T`
}
```

To do more, ask for a type that has the ability, with a *trait bound*:

```rust
fn is_same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

is_same(2, 2); // => true
```

The [Traits concept][concept-traits] covers these bounds.

This differs from templates in C++: the compiler checks a generic function once, when it is defined, and not each time that it is used.

## No cost at run time

The compiler makes a copy of the code for each type that is really used, which is called [*monomorphization*][ref-book-monomorphization].
So generic code is as fast as code that was written for one type.
The price is a larger program, which takes longer to compile.

## Parameters that are numbers

A type can also have a [number as a parameter][ref-reference-const-generics], as arrays do:

```rust
fn first_and_last<const N: usize>(values: [i32; N]) -> (i32, i32) {
    (values[0], values[N - 1])
}

first_and_last([4, 5, 6]); // => (4, 6)
```

This is rarely needed.

[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[concept-results]: https://exercism.org/tracks/rust/concepts/results
[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[ref-book-generics]: https://doc.rust-lang.org/book/ch10-01-syntax.html
[ref-book-monomorphization]: https://doc.rust-lang.org/book/ch10-01-syntax.html#performance-of-code-using-generics
[ref-reference-const-generics]: https://doc.rust-lang.org/reference/items/generics.html#const-generics
