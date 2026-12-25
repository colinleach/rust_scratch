# Hints

## General

- The [Reference Counting concept][concept-reference-counting] shows how `Rc` and `Weak` work.
- The powers are inside an [`Option`][concept-options].
  Match on a reference to it, so that the power does not move out of the human.

## 1. Give power to the people

- A new power goes into a new `Rc`.

## 2. Use the power

- Cloning an `Rc` makes another pointer to the same value.

## 3. Measure the intensity of a power

- One function of `Rc` returns the [count of its owners][ref-std-strong-count].
- Do not clone the pointer before you count.

## 4. Compare the influence

- Match on a tuple with both influences.
- `==` would compare the effects, but there is a function that compares the [pointers][ref-std-ptr-eq].

## 5. Watch a power

- `Rc::downgrade` makes a [`Weak`][ref-std-weak] pointer.

## 6. Look into the crystal

- `upgrade` returns an `Option` with an `Rc`.

[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-reference-counting]: https://exercism.org/tracks/rust/concepts/reference-counting
[ref-std-ptr-eq]: https://doc.rust-lang.org/std/rc/struct.Rc.html#method.ptr_eq
[ref-std-strong-count]: https://doc.rust-lang.org/std/rc/struct.Rc.html#method.strong_count
[ref-std-weak]: https://doc.rust-lang.org/std/rc/struct.Weak.html
