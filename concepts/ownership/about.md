# About

Every program has to give back the memory that it no longer needs.
Many languages leave this to a [garbage collector][wiki-garbage], and others, such as C, to the programmer.
Rust has a third way: [*ownership*][ref-book-ownership], a set of rules that the compiler checks.

1. Each value has an *owner*, the variable that holds it.
2. There is only one owner at a time.
3. When the owner goes out of scope, the value is *dropped*, and its memory is freed.

## Moving

Assigning a `String` to another variable makes that variable the new owner.
The value has *moved*, and the old name cannot be used any more:

```rust
let gift = "book".to_string();
let parcel = gift;
println!("{gift}"); // Error: borrow of moved value: `gift`
```

If both names stayed valid, both would free the same memory at the end.

A move is cheap: the text itself stays where it is in memory, and only a few numbers, such as its address and length, are passed on.

[Calling a function][ref-book-functions] moves its arguments in the same way, and `return` moves the result to the caller:

```rust
fn wrap(gift: String) -> String {
    format!("a wrapped {gift}")
}

let gift = "book".to_string();
let parcel = wrap(gift);
parcel; // => "a wrapped book"
```

A signature shows who will own what.
`gift: String` means "give it to me", and `-> String` means "now it is yours".

A function that takes a value only to look at it is a nuisance for its callers, who have to give the value away.
[References][concept-references] solve this: a function can *borrow* a value, without owning it.
A [`&str`][concept-strings] is such a reference.

### Taking a value apart

Moving one part out of a tuple leaves the other parts usable, but [not the tuple as a whole][ref-example-partial-move]:

```rust
let parcel = ("book".to_string(), "card".to_string());
let gift = parcel.0;
parcel.1; // => "card"
```

```rust
let parcel = ("book".to_string(), "card".to_string());
let gift = parcel.0;
println!("{parcel:?}"); // Error: borrow of partially moved value: `parcel`
```

### Moves in branches and loops

If a value may have been moved, it counts as moved.
In a loop, this means that a value cannot be moved in the first round and used again in the second:

```rust
let gift = "book".to_string();
for _ in 0..2 {
    let parcel = gift; // Error: use of moved value: `gift`
}
```

A variable that is `mut` can be given a new value after a move, and then be used again.

## Changing a value

The owner decides whether a value can change.
It does not matter whether the previous owner was `mut`:

```rust
fn add_card(mut gift: String) -> String {
    gift.push_str(" with a card");
    gift
}

let gift = "book".to_string();
add_card(gift); // => "book with a card"
```

`mut` before a parameter is a matter for the function only, and callers need not know.

## Dropping

At the end of a block, the variables that were defined in it are dropped, the last one first.
Only values that have not moved away are dropped there.

This is not only about memory.
A file is closed when its owner goes out of scope, and a lock is released.
With the trait `Drop`, your own types can do something at this moment, as the [Traits concept][concept-traits] shows.

[`drop`][ref-std-drop] ends a value early.
It is an ordinary function, which takes the value and does nothing with it.

## `Copy`

Types that are small and simple are copied instead of moved.
They have the trait [`Copy`][ref-std-copy]:

- all numbers, `bool` and `char`;
- shared references, such as `&str`;
- tuples and arrays, if all their parts are `Copy`.

```rust
let price = 12;
let old_price = price;
price + old_price; // => 24
```

`String` and `Vec` are not `Copy`, and neither is any type that has something to free.

## `clone`

[`clone`][ref-book-clone] makes a full copy of a value, with an owner of its own:

```rust
let gift = "book".to_string();
let second_gift = gift.clone();
format!("{gift} and {second_gift}"); // => "book and book"
```

Rust never does this silently, so the cost of a copy is always visible in the code.

When the compiler complains about a move, it often suggests `clone`.
That works, but first check for a better way:

- use the value before it moves, by changing the order of two lines;
- let the function borrow the value;
- let the function give the value back.

Still, a `clone` that makes the code simpler is nothing to be ashamed of.

[concept-references]: https://exercism.org/tracks/rust/concepts/references
[concept-strings]: https://exercism.org/tracks/rust/concepts/strings
[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[ref-book-clone]: https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#variables-and-data-interacting-with-clone
[ref-book-functions]: https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#ownership-and-functions
[ref-book-ownership]: https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html
[ref-example-partial-move]: https://doc.rust-lang.org/rust-by-example/scope/move/partial_move.html
[ref-std-copy]: https://doc.rust-lang.org/std/marker/trait.Copy.html
[ref-std-drop]: https://doc.rust-lang.org/std/mem/fn.drop.html
[wiki-garbage]: https://en.wikipedia.org/wiki/Garbage_collection_(computer_science)
