# About

A [*reference*][ref-book-references] gives access to a value without owning it.
Making one is called *borrowing*: as in real life, the owner gets the value back.

## Shared references

`&` makes a [*shared reference*][ref-reference-borrow], which can read the value:

```rust
fn is_long(title: &String) -> bool {
    title.len() > 10
}

let title = "Dune".to_string();
is_long(&title); // => false
title; // => "Dune"
```

The `&` is needed in both places: in the type of the parameter, and in the call.

A shared reference is [`Copy`][concept-ownership], so it can be passed on as often as you like.

### `&str` and `&String`

A `&str` refers to some text, and a `&String` to a `String`.
Rust turns a `&String` into a `&str` where one is needed, but not the other way round.
So a function with a `&str` parameter accepts more, and is always the better choice:

```rust
fn starts_well(title: &str) -> bool {
    title.starts_with("The")
}

let title = "The Hobbit".to_string();
starts_well(&title); // => true
starts_well("Dune"); // => false
```

The same goes for [vectors and slices][concept-slices].

## Mutable references

`&mut` makes a [*mutable reference*][ref-book-mutable], which can also change the value:

```rust
fn add_ending(title: &mut String) {
    title.push_str(" II");
}

let mut title = "Dune".to_string();
add_ending(&mut title);
title; // => "Dune II"
```

The variable itself has to be `mut`:

```rust
let title = "Dune".to_string();
add_ending(&mut title); // Error: cannot borrow `title` as mutable, as it is not declared as mutable
```

The `&mut` in the call shows a reader that this function may change the value.

## Dereferencing

[`*`][ref-reference-deref] stands for the value that a reference points to:

```rust
fn double(price: &mut u32) {
    *price *= 2;
}

let mut price = 12;
double(&mut price);
price; // => 24
```

Without the `*`, the compiler complains that it cannot multiply a `&mut u32`.

Often you do not need the `*`:

- method calls and fields find the value by themselves, as in `title.len()`;
- `format!` and `println!` show the value, not its address;
- arithmetic works with a shared reference to a number, as in `price + 1`.

A comparison needs the same type on both sides: `*price == 12` or `price == &12`.

A value that is not `Copy` cannot be moved out of a reference, since it belongs to someone else:

```rust
fn take(title: &String) -> String {
    *title // Error: cannot move out of `*title` which is behind a shared reference
}
```

`title.clone()` would work.

## The rules of borrowing

At any one time, a value can have either any number of shared references, or a single mutable one:

```rust
let mut title = "Dune".to_string();
let first = &title;
let second = &mut title; // Error: cannot borrow `title` as mutable because it is also borrowed as immutable
println!("{first} {second}");
```

```rust
let mut title = "Dune".to_string();
let first = &mut title;
let second = &mut title; // Error: cannot borrow `title` as mutable more than once at a time
println!("{first} {second}");
```

These rules prevent whole classes of mistakes, such as a list that changes while a loop goes through it, or two threads that write to the same place.

A reference counts only until it is used for the last time.
So this is fine:

```rust
let mut title = "Dune".to_string();
let first = &title;
println!("{first}"); // => Dune
let second = &mut title;
second.push_str(" II");
title; // => "Dune II"
```

While a value is borrowed, its owner cannot move it or change it either.

Two different variables can each have a mutable reference, and so can two parts of one tuple.

## No dangling references

A reference can never outlive its value.
This function would return a reference to a string that is dropped at its end:

```rust
fn make_title() -> &str { // Error: missing lifetime specifier
    let title = "Dune".to_string();
    &title
}
```

Return the `String` itself instead.
The compiler's message talks about *lifetimes*, which have [a concept of their own][concept-lifetimes].

Only the raw pointers of [`unsafe` code][concept-unsafe] have no such guarantee.

## Which one to choose

| Parameter | The function can                | After the call, the caller |
| --------- | ------------------------------- | -------------------------- |
| `&T`      | read the value                  | still has the value        |
| `&mut T`  | read and change the value       | has the changed value      |
| `T`       | do anything, and keep the value | no longer has the value    |

`T` stands for any type.
Choose the first row in which the function can do its job.
For small `Copy` types, such as numbers, take the value itself instead of a `&T`.

[concept-lifetimes]: https://exercism.org/tracks/rust/concepts/lifetimes
[concept-ownership]: https://exercism.org/tracks/rust/concepts/ownership
[concept-slices]: https://exercism.org/tracks/rust/concepts/slices
[concept-unsafe]: https://exercism.org/tracks/rust/concepts/unsafe
[ref-book-mutable]: https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html#mutable-references
[ref-book-references]: https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html
[ref-reference-borrow]: https://doc.rust-lang.org/reference/expressions/operator-expr.html#borrow-operators
[ref-reference-deref]: https://doc.rust-lang.org/reference/expressions/operator-expr.html#the-dereference-operator
