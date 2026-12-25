# About

Safe Rust guarantees that there are no dangling references, no accesses outside of an array, and no data races.
The compiler can prove this only for a part of all correct programs.
For the rest, there is [`unsafe`][ref-book-unsafe], with which the programmer takes over the responsibility.

Typical uses are:

- calling functions of other languages, such as C;
- talking to hardware or to the operating system;
- data structures that the rules of borrowing do not allow;
- rarely, more speed.

## What it allows

In an `unsafe` block, you can do these [additional things][ref-reference-unsafe]:

- read or write through a raw pointer;
- call an `unsafe` function;
- access a `static mut`;
- read a field of a `union`.

Implementing an `unsafe` trait, such as `Send`, needs `unsafe impl`.

Everything else is checked as usual.
The rules of [borrowing][concept-references] hold for references in the block, too.

## Raw pointers

[Raw pointers][ref-std-pointer] have the types `*const T` and `*mut T`.
Making one is safe, but using it is not:

```rust
let mut number = 42;
let pointer = &raw mut number;
unsafe {
    *pointer += 1;
}
number; // => 43
```

```rust
let number = 42;
let pointer = &raw const number;
let copy = *pointer; // Error: dereference of raw pointer is unsafe and requires unsafe function or block
```

Unlike references, they can be null, can point to memory that is gone, and can overlap with other pointers in any way.

## Unsafe functions

An `unsafe fn` has conditions that the caller has to meet.
They belong in its documentation, under the heading "Safety":

```rust
/// Returns the first value.
///
/// # Safety
///
/// `values` must not be empty.
unsafe fn first_unchecked(values: &[i32]) -> i32 {
    unsafe { *values.get_unchecked(0) }
}

let values = [7, 8, 9];
// SAFETY: the array has three values.
unsafe { first_unchecked(&values) }; // => 7
```

The compiler warns if the body has no `unsafe` block of its own, so that each promise is visible.

Functions of other languages are declared in an `extern` block:

```rust
unsafe extern "C" {
    fn abs(number: i32) -> i32;
}

// SAFETY: -3 is not `i32::MIN`, whose absolute value does not fit.
unsafe { abs(-3) }; // => 3
```

If a function can be called with any argument, it can be declared with `safe fn`.
This is a promise as well, and calls then need no `unsafe` block.

## Safe functions around unsafe code

Most `unsafe` code is hidden inside a safe function, which checks the conditions or makes sure in another way that they are met:

```rust
fn ends(values: &mut [i32]) -> Option<(&mut i32, &mut i32)> {
    if values.len() < 2 {
        return None;
    }
    let last = values.len() - 1;
    let pointer = values.as_mut_ptr();
    // SAFETY: both indexes are inside the slice, and they are different.
    unsafe { Some((&mut *pointer, &mut *pointer.add(last))) }
}

let mut values = [1, 2, 3];
if let Some((first, last)) = ends(&mut values) {
    std::mem::swap(first, last);
}
values; // => [3, 2, 1]
```

Such a function is *sound* if no safe code can use it to do something wrong.
`Vec`, `Rc`, `Mutex` and many others are made in this way.

Often there is a safe solution already.
Here, `split_first_mut` would do the job.

## Undefined behavior

If a promise is wrong, the program has [*undefined behavior*][ref-reference-undefined].
The compiler relies on the promise, so the results can be strange, and may show up only later, in another place, or in a release build.

Some examples are:

- using memory that has been freed, or was never filled;
- two mutable references to the same value at the same time;
- a data race;
- a value that its type does not have, such as a `bool` that is 2.

## If you need it

- Look for a safe function or a well-known crate first.
- Keep the blocks small, and give the reason in a comment that starts with `SAFETY:`.
- Hide them behind a safe function, in a [module][concept-modules] of their own.
- Run your tests with [Miri][web-miri], a tool that finds many kinds of undefined behavior.
- Read [the Rustonomicon][web-nomicon] first.

`#![forbid(unsafe_code)]` at the top of a crate makes sure that there is none of it.

[concept-modules]: https://exercism.org/tracks/rust/concepts/modules
[concept-references]: https://exercism.org/tracks/rust/concepts/references
[ref-book-unsafe]: https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html
[ref-reference-undefined]: https://doc.rust-lang.org/reference/behavior-considered-undefined.html
[ref-reference-unsafe]: https://doc.rust-lang.org/reference/unsafety.html
[ref-std-pointer]: https://doc.rust-lang.org/std/primitive.pointer.html
[web-miri]: https://github.com/rust-lang/miri
[web-nomicon]: https://doc.rust-lang.org/nomicon/
