# Introduction

## Reference Counting

Every value has exactly one owner.
But sometimes several parts of a program need the same value, and none of them knows which will be the last to use it.

For this there is `Rc`, a pointer that is *reference counted*.
It keeps the value on the heap like a `Box`, together with a count of its owners:

```rust
use std::rc::Rc;

let song = Rc::new("Yesterday".to_string());
let copy = Rc::clone(&song);
Rc::strong_count(&song); // => 2
```

`Rc::clone` does not copy the text.
It makes another pointer to the same value, and adds 1 to the count, so it is very cheap.
`song.clone()` does the same.

When a pointer is dropped, the count goes down by 1.
At 0, the value is dropped, too.
The function `drop` takes a value, and drops it at once:

```rust
drop(song);
Rc::strong_count(&copy); // => 1
copy.len(); // => 9
```

As with a `Box`, you can call the methods of the value directly.

All the owners can only read the value, since none of them has it for itself.

An `Rc` can also be in a field, for instance in an `Option`.
Match on a reference to the field, so that the pointer stays where it is:

```rust
struct Player {
    song: Option<Rc<String>>,
}

let player = Player { song: Some(Rc::new("Yesterday".to_string())) };
if let Some(song) = &player.song {
    println!("{song} has {} owner", Rc::strong_count(song)); // => Yesterday has 1 owner
}
```

### The same value, or an equal one

`==` compares the values.
`Rc::ptr_eq` tells whether two pointers lead to the very same value:

```rust
let first = Rc::new(5);
let second = Rc::new(5);
let third = Rc::clone(&first);
first == second; // => true
Rc::ptr_eq(&first, &second); // => false
Rc::ptr_eq(&first, &third); // => true
```

### `Weak` pointers

Two values that own each other would never be dropped, since neither count would reach 0.
A `Weak` pointer avoids this, since it does not count as an owner.
`Rc::downgrade` makes one.
It does not keep the value alive, so the value may be gone when you want to use it.
That is why `upgrade` returns an `Option`:

```rust
use std::rc::Weak;

let song = Rc::new("Yesterday".to_string());
let bookmark: Weak<String> = Rc::downgrade(&song);
Rc::strong_count(&song); // => 1
bookmark.upgrade(); // => Some("Yesterday")
drop(song);
bookmark.upgrade(); // => None
```

If there is a value, `upgrade` gives a new `Rc`, which counts for as long as you keep it.
