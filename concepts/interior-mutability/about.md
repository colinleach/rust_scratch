# About

The rules of [borrowing][concept-references] are checked by the compiler: many shared references, or a single mutable one.
It rejects every program that it cannot prove to be correct, and so also some correct ones.

A type with *interior mutability* allows changes through a shared reference, and makes sure in another way that the rules are kept.

## `Cell`

A [`Cell`][ref-std-cell] never lends out its value.
It can only be copied out, or replaced as a whole:

```rust
use std::cell::Cell;

let visits = Cell::new(0);
visits.set(visits.get() + 1);
visits.get(); // => 1
visits.replace(10); // => 1
visits.get(); // => 10
```

`get` needs a type that is `Copy`.
For other types, `replace` and `set` still work, and so does `take`, if the type has a default value.

A `Cell` cannot panic, and costs nothing, so prefer it for numbers, flags and other small values.

## `RefCell`

A [`RefCell`][ref-std-refcell] lends out its value, and counts the borrows while the program runs:

```rust
use std::cell::RefCell;

let names = RefCell::new(vec!["Ada"]);
names.borrow_mut().push("Bob");
names.borrow().len(); // => 2
```

`borrow` and `borrow_mut` return *guards*, which behave like references.
The borrow ends when the guard is dropped.

Breaking the rules is not a compile error any more, but a panic:

```rust
let reader = names.borrow();
names.borrow_mut().push("Cyd"); // Panics: already borrowed
```

A guard without a name lives until the end of its statement.
For `match`, `if let` and `for`, this includes the block:

```rust
if let Some(last) = names.borrow().last() {
    names.borrow_mut().push(last); // Panics: already borrowed
}
```

To be on the safe side:

- keep borrows short, and do not return guards from your methods;
- copy what you need out of the `RefCell` first, in a statement of its own;
- do not call unknown code, such as a closure from a caller, during a borrow;
- where a conflict is normal, use [`try_borrow_mut`][ref-std-try-borrow-mut], which returns a [`Result`][concept-results].

```rust
let names = RefCell::new(vec!["Ada"]);
let reader = names.borrow();
names.try_borrow_mut().is_err(); // => true
drop(reader);
names.try_borrow_mut().is_err(); // => false
```

## With `Rc`

`Rc<RefCell<T>>` is a value with [several owners][concept-reference-counting] that all can change it:

```rust
use std::rc::Rc;

let playlist = Rc::new(RefCell::new(Vec::new()));
let same_playlist = Rc::clone(&playlist);
same_playlist.borrow_mut().push("Yesterday");
playlist.borrow().len(); // => 1
```

This is how most other languages treat all their objects.
In Rust, it is the exception, since it is harder to see who changes what.
Often a vector that owns all the values, and indexes in place of pointers, is simpler.

## When to use it

- A method that takes `&self` has to change something that the caller does not see, such as a counter or a cache.
- A trait prescribes `&self`, but your type has to remember something.
- A value is shared through an `Rc`.

If `&mut self` works, use that: then the compiler finds the mistakes, and not your users.

## Relatives

- [`OnceCell`][ref-std-once-cell] is filled only once, when the value is first needed, and can then be read without any guards.
- `Cell` and `RefCell` cannot be shared between threads.
  [`Mutex`, `RwLock` and the atomic types][concept-shared-state] do the same job there.

[concept-reference-counting]: https://exercism.org/tracks/rust/concepts/reference-counting
[concept-references]: https://exercism.org/tracks/rust/concepts/references
[concept-results]: https://exercism.org/tracks/rust/concepts/results
[concept-shared-state]: https://exercism.org/tracks/rust/concepts/shared-state
[ref-std-cell]: https://doc.rust-lang.org/std/cell/struct.Cell.html
[ref-std-once-cell]: https://doc.rust-lang.org/std/cell/struct.OnceCell.html
[ref-std-refcell]: https://doc.rust-lang.org/std/cell/struct.RefCell.html
[ref-std-try-borrow-mut]: https://doc.rust-lang.org/std/cell/struct.RefCell.html#method.try_borrow_mut
