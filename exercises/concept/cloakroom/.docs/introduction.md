# Introduction

## Ownership

Every value in Rust has one *owner*: the variable that holds it.
There is never more than one owner at a time.

### Moving

Assigning a `String` to another variable makes that variable the new owner.
The value has *moved*, and the old name cannot be used any more:

```rust
let gift = "book".to_string();
let parcel = gift;
println!("{gift}"); // Error: borrow of moved value: `gift`
```

The same happens when you pass a value to a function, or put it into a tuple:

```rust
fn wrap(gift: String) -> String {
    format!("a wrapped {gift}")
}

let gift = "book".to_string();
let parcel = wrap(gift);
parcel; // => "a wrapped book"
```

After the call, the function owns the string, and `gift` cannot be used here any more.

A function gives a value away by returning it, and then the caller owns it.

`format!` and `println!` only look at their values, and do not take them.
So the order can matter: look at a value first, and move it last.

```rust
fn weigh(gift: String) -> (usize, String) {
    (gift.len(), gift)
}

weigh("book".to_string()); // => (4, "book")
```

With `(gift, gift.len())`, the string would have moved into the tuple before `len` could look at it.

### The end of a value

When its owner goes out of scope, which mostly means at the closing brace of a block, the value is *dropped*: its memory is freed.
A program needs no garbage collector for this, and you do not have to do anything.

### Copying

Simple types, such as numbers, `bool`, `char` and `&str`, are copied instead of moved.
They are said to be `Copy`, and both names can be used afterwards:

```rust
let price = 12;
let old_price = price;
price + old_price; // => 24
```

A tuple is `Copy` if all its parts are.

A `String` is not `Copy`, since a copy of a long text takes time and memory.
If you do need a second one, ask for it with `clone`:

```rust
let gift = "book".to_string();
let second_gift = gift.clone();
format!("{gift} and {second_gift}"); // => "book and book"
```
