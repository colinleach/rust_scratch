# Introduction

## Interior Mutability

A value can be changed only by its owner, or through a mutable reference, of which there is never more than one.
The compiler checks this, and sometimes it is too strict.

Two types allow changes through a shared reference.
This is called *interior mutability*.

### `Cell`

A `Cell` holds a small value, such as a number.
`get` returns a copy of it, and `set` puts in a new one:

```rust
use std::cell::Cell;

let visits = Cell::new(0);
visits.set(visits.get() + 1);
visits.get(); // => 1
```

`visits` is not declared with `mut`.

### `RefCell`

A `RefCell` can hold any value, and lends it out:

- `borrow` gives a shared reference;
- `borrow_mut` gives a mutable one.

```rust
use std::cell::RefCell;

let names = RefCell::new(vec!["Ada"]);
names.borrow_mut().push("Bob");
names.borrow().len(); // => 2
```

The rules are the same as ever: many readers, or a single writer.
But they are now checked while the program runs, and breaking them is a **panic**:

```rust
let reader = names.borrow();
names.borrow_mut().push("Cyd"); // Panics: already borrowed
```

So keep each borrow short.
It ends when the variable goes out of scope.
Without a variable, it ends with the statement, but the statement of a `match` or an `if let` includes the whole block:

```rust
if let Some(last) = names.borrow().last() {
    names.borrow_mut().push(last); // Panics: already borrowed
}
```

Get what you need first, in a statement of its own:

```rust
let names = RefCell::new(vec!["Ada"]);
let last = names.borrow().last().copied();
if let Some(name) = last {
    names.borrow_mut().push(name);
}
names.borrow().len(); // => 2
```

`try_borrow_mut` returns a `Result` instead of a panic.

### Shared and changeable

An `Rc` gives a value several owners, but none of them can change it.
With a `RefCell` inside, all of them can:

```rust
use std::rc::Rc;

let playlist = Rc::new(RefCell::new(Vec::new()));
let same_playlist = Rc::clone(&playlist);
same_playlist.borrow_mut().push("Yesterday");
playlist.borrow().len(); // => 1
```
