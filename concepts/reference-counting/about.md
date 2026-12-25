# About

[Ownership][concept-ownership] gives each value one owner, and the value is dropped together with it.
Sometimes there is no natural owner: several parts of a program use the value, and it should live until the last of them is done.

[`Rc`][ref-std-rc] allows this, by [*reference counting*][wiki-reference-counting].
It is a pointer to a value on the heap, next to which there is a count of the owners:

```rust
use std::rc::Rc;

let song = Rc::new("Yesterday".to_string());
let copy = Rc::clone(&song);
Rc::strong_count(&song); // => 2
drop(song);
Rc::strong_count(&copy); // => 1
copy.len(); // => 9
```

`Rc::clone(&song)` copies the pointer, and not the text, so it takes the same short time for any value.
`song.clone()` is the same, but many people prefer the long form, since it shows that nothing expensive happens.

## Only for reading

Since there may be other owners, an `Rc` gives only shared references to its value:

```rust
let song = Rc::new("Yesterday".to_string());
song.push('!'); // Error: cannot borrow data in an `Rc` as mutable
```

There are ways to change the value:

- `Rc::get_mut` gives a mutable reference if there is only one owner, and `None` otherwise;
- `Rc::make_mut` clones the value first if there are several owners, so that the others do not see the change;
- a `RefCell` inside the `Rc` allows changes that all the owners see, which is [interior mutability][concept-interior-mutability].

```rust
let mut song = Rc::new("Yesterday".to_string());
let copy = Rc::clone(&song);
Rc::make_mut(&mut song).push('!');
song; // => "Yesterday!"
copy; // => "Yesterday"
```

`Rc::try_unwrap` takes the value out, if there is only one owner.

## The same or equal

`==` compares the values, and [`Rc::ptr_eq`][ref-std-ptr-eq] the pointers:

```rust
let first = Rc::new(5);
let second = Rc::new(5);
first == second; // => true
Rc::ptr_eq(&first, &second); // => false
```

## Cycles and `Weak`

If two values own each other, their counts never reach 0, and they are never dropped.
This is a *memory leak*: not unsafe, but a waste.

A [`Weak`][ref-std-weak] pointer does not count as an owner, and so breaks such a [cycle][ref-book-weak].
In a tree, for instance, a parent owns its children with `Rc`, and each child has a `Weak` pointer to its parent.

`Rc::downgrade` makes a `Weak`, and `upgrade` tries to get back to an `Rc`:

```rust
use std::rc::Weak;

let song = Rc::new("Yesterday".to_string());
let bookmark: Weak<String> = Rc::downgrade(&song);
Rc::weak_count(&song); // => 1
bookmark.upgrade(); // => Some("Yesterday")
drop(song);
bookmark.upgrade(); // => None
```

The value is dropped when the last `Rc` is gone, even if there are `Weak` pointers left.

## Which pointer to choose

| Pointer  | Owners             | Between threads       |
| -------- | ------------------ | --------------------- |
| `&T`     | none, only borrows | yes, if `T` allows it |
| `Box<T>` | one                | yes, if `T` allows it |
| `Rc<T>`  | several            | no                    |
| `Arc<T>` | several            | yes                   |

[`Box`][concept-boxes] and references are enough for most programs.
Reach for `Rc` only if a value really has several owners.

`Rc` is not safe to share between threads, and the compiler prevents it.
[`Arc`][concept-shared-state] works in the same way, but counts in a manner that is safe, and a little slower.

`Rc<str>` holds text without a `String` in between, and is handy if many places keep the same text:

```rust
let name: Rc<str> = Rc::from("Yesterday");
let copies = vec![Rc::clone(&name); 3];
copies.len(); // => 3
Rc::strong_count(&name); // => 4
```

[concept-boxes]: https://exercism.org/tracks/rust/concepts/boxes
[concept-interior-mutability]: https://exercism.org/tracks/rust/concepts/interior-mutability
[concept-ownership]: https://exercism.org/tracks/rust/concepts/ownership
[concept-shared-state]: https://exercism.org/tracks/rust/concepts/shared-state
[ref-book-weak]: https://doc.rust-lang.org/book/ch15-06-reference-cycles.html
[ref-std-ptr-eq]: https://doc.rust-lang.org/std/rc/struct.Rc.html#method.ptr_eq
[ref-std-rc]: https://doc.rust-lang.org/std/rc/struct.Rc.html
[ref-std-weak]: https://doc.rust-lang.org/std/rc/struct.Weak.html
[wiki-reference-counting]: https://en.wikipedia.org/wiki/Reference_counting
