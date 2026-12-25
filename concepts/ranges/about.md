# About

A [*range*][ref-reference-range] is a series of values from a start to an end:

- `1..5` leaves out the end: 1, 2, 3, 4;
- `1..=5` includes it: 1, 2, 3, 4, 5.

The first form is the more common one.
Its length is the end minus the start, and it fits positions that count from 0: `0..n` has `n` values.

## `for` loops

[`for`][ref-book-for] runs a block once for each value:

```rust
let mut total = 0;
for number in 1..=5 {
    total += number;
}
total; // => 15
```

In each round, `number` is a new variable with the next value.
Changing it would not change the course of the loop, so there is no way to write `for (i = 0; i < n; i++)` as in JavaScript and Java.
If the loop has to do more than step through a series, use [`while`][concept-loops].

`_` in place of a name shows that the value is not needed:

```rust
let mut doubled = 1;
for _ in 0..10 {
    doubled *= 2;
}
doubled; // => 1024
```

`break`, `continue` and labels work as in the other loops.

A `for` loop goes through other collections as well, such as [slices][concept-slices].

## Empty ranges and counting down

A range is empty if its start is after its end, and `5..5` is, too, since it leaves out the 5.
This is not an error:

```rust
(5..1).is_empty(); // => true
```

To count down, turn a range around with [`rev`][ref-std-rev]:

```rust
for number in (1..=3).rev() {
    println!("{number}");
}
// => 3
// => 2
// => 1
```

## Steps

[`step_by`][ref-std-step-by] takes larger steps.
The first value is always the start of the range:

```rust
for number in (0..10).step_by(4) {
    println!("{number}");
}
// => 0
// => 4
// => 8
```

The parentheses around the range are needed.
`0..10.step_by(4)` would call the method on `10`.

The order matters when both methods are used:

```rust
for number in (0..10).rev().step_by(4) {
    println!("{number}");
}
// => 9
// => 5
// => 1
```

A step of 0 is a panic.
A floating-point range can be tested with `contains`, but not used in a loop, since it is not clear which value comes next:

```rust
for number in 0.0..1.0 { // Error: is not an iterator
}
```

## Testing with `contains`

`contains` says whether a value lies in a range, which is shorter than two comparisons:

```rust
let age = 14;
(13..=19).contains(&age); // => true
age >= 13 && age <= 19; // => true
```

The `&` makes a [reference][concept-references], which means that `contains` only looks at the value.

## Ranges without a start or an end

Either end can be left out:

```rust
(18..).contains(&40); // => true
(..=17).contains(&40); // => false
```

`for number in 1..` never ends by itself, so it needs a `break`.

Such ranges are used mostly to pick out a part of a [string][concept-strings] or [slice][concept-slices], and in the patterns of [`match`][concept-pattern-matching].

## Types

A range is a value like any other, which can be stored and returned.
Each form has its own type, in the module `std::ops`:

| Form    | Type                                        |
| ------- | ------------------------------------------- |
| `1..5`  | [`Range`][ref-std-range]                    |
| `1..=5` | [`RangeInclusive`][ref-std-range-inclusive] |
| `1..`   | `RangeFrom`                                 |
| `..5`   | `RangeTo`                                   |
| `..=5`  | `RangeToInclusive`                          |

```rust
use std::ops::RangeInclusive;

fn dice() -> RangeInclusive<u32> {
    1..=6
}

let faces = dice();
*faces.start(); // => 1
*faces.end(); // => 6
```

`start` and `end` give [references][concept-references], and `*` gets to the value.

A `for` loop uses up the range, so a range that was stored cannot be used again after it, as the [Ownership concept][concept-ownership] explains:

```rust
let faces = 1..=6;
for face in faces {}
faces.contains(&3); // Error: borrow of moved value: `faces`
```

The type in angle brackets is that of the values.
The [Generics concept][concept-generics] explains this notation.

Ranges can be made of any type of integer, and of characters, which go in the order of their codes:

```rust
for letter in 'a'..='c' {
    println!("{letter}");
}
// => a
// => b
// => c
```

The type of a single character is `char`, which the [Chars concept][concept-chars] covers.

[concept-chars]: https://exercism.org/tracks/rust/concepts/chars
[concept-generics]: https://exercism.org/tracks/rust/concepts/generics
[concept-loops]: https://exercism.org/tracks/rust/concepts/loops
[concept-ownership]: https://exercism.org/tracks/rust/concepts/ownership
[concept-pattern-matching]: https://exercism.org/tracks/rust/concepts/pattern-matching
[concept-references]: https://exercism.org/tracks/rust/concepts/references
[concept-slices]: https://exercism.org/tracks/rust/concepts/slices
[concept-strings]: https://exercism.org/tracks/rust/concepts/strings
[ref-book-for]: https://doc.rust-lang.org/book/ch03-05-control-flow.html#looping-through-a-collection-with-for
[ref-reference-range]: https://doc.rust-lang.org/reference/expressions/range-expr.html
[ref-std-range-inclusive]: https://doc.rust-lang.org/std/ops/struct.RangeInclusive.html
[ref-std-range]: https://doc.rust-lang.org/std/ops/struct.Range.html
[ref-std-rev]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.rev
[ref-std-step-by]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.step_by
