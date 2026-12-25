# About

## Integers

Whole numbers are called [*integers*][ref-book-numbers], and Rust has several types for them.
The names give the number of bits, and so the range of values:

| Signed  | Unsigned | Smallest and largest signed values |
| ------- | -------- | ---------------------------------- |
| `i8`    | `u8`     | -128 to 127                        |
| `i16`   | `u16`    | -32,768 to 32,767                  |
| `i32`   | `u32`    | -2,147,483,648 to 2,147,483,647    |
| `i64`   | `u64`    | 19 digits                          |
| `i128`  | `u128`   | 39 digits                          |
| `isize` | `usize`  | depends on the computer            |

An *unsigned* type has no negative values, so its largest value is about twice that of the signed type: a `u8` goes from 0 to 255.
The constants `MIN` and `MAX` give the limits:

```rust
i32::MAX; // => 2147483647
u8::MAX; // => 255
```

Use `i32` unless you have a reason for another type.
`u32` suits a number that cannot be negative, and `usize` is the type of positions and lengths, such as those of [vectors][concept-vectors].

## Floating-point numbers

[`f64`][ref-book-floats] is the type of numbers with a fractional part.
`f32` is a smaller version, with only about 7 digits of precision.

```rust
2.0; // => 2.0
1.5e3; // => 1500.0
```

A literal such as `2` is an integer, and `2.0` or `2e0` is a floating-point number.
Most decimal fractions cannot be stored exactly, as in [nearly every language][web-floating-point]:

```rust
0.1 + 0.2; // => 0.30000000000000004
```

So do not test whether two floating-point results are exactly equal.

## Choosing the type of a literal

The compiler works out the type of a number from the way it is used.
If nothing settles it, an integer is an `i32`, and a floating-point number an `f64`.
To choose, add the type after `let`, or at the end of the number:

```rust
let small: u8 = 200;
let large = 200_u64;
```

A number that does not fit is an error:

```rust
let small: u8 = 300; // Error: literal out of range for `u8`
```

## Arithmetic

[`+`, `-`, `*`, `/` and `%`][ref-book-operations] work on every type of number, but both sides must have the same type:

```rust
7.0 / 2.0; // => 3.5
```

```rust
7.0 / 2; // Error: cannot divide `{float}` by `{integer}`
```

Dividing integers cuts off the fraction, and `%` gives the remainder.
With negative numbers, the division rounds towards zero, and the remainder has the sign of the left side.
This differs from Python, which rounds down:

```rust
7 / 2; // => 3
7 % 2; // => 1
-7 / 2; // => -3
-7 % 2; // => -1
```

[`rem_euclid`][ref-std-i32] gives a remainder that is never negative:

```rust
(-7_i32).rem_euclid(2); // => 1
```

This is a *method*, a function that is called with a dot after its first argument.
Here the literal needs a type, since the compiler has to know which type's method to call.

Dividing an integer by zero stops the program, which is called a *panic*.
Dividing a floating-point number by zero does not:

```rust
1.0 / 0.0; // => inf
```

```rust
fn share(cakes: u32, people: u32) -> u32 {
    cakes / people
}

share(4, 0); // Panics: attempt to divide by zero
```

## Conversion

Numbers never change type by themselves.
[`as`][ref-reference-as] converts them:

```rust
let boxes: u32 = 3;
boxes as f64 * 1.5; // => 4.5
```

`as` comes before the arithmetic operators, so `a + b as f64` converts only `b`.

`as` never fails, but the result may not be what you want:

```rust
3.99 as u32; // => 3
-1.5 as u32; // => 0
300_i32 as u8; // => 44
-1_i32 as u32; // => 4294967295
```

- From a floating-point number to an integer, the fraction is cut off, and a value outside the range becomes the nearest limit.
- Between integers, a value that does not fit loses its highest bits.

For a conversion that can never lose anything, `f64::from(boxes)` does the same as `as`, and does not compile if the types would allow a loss.
The [Conversions concept][concept-conversions] covers this, and conversions that report a failure.

## Overflow

A result that does not fit its type is called *overflow*.
While you develop and test a program, overflow is a panic:

```rust
fn next(ticket: u8) -> u8 {
    ticket + 1
}

next(255); // Panics: attempt to add with overflow
```

In a release build, made for speed, the result *wraps around* instead: here, to 0.
Subtraction with unsigned types is the most common case: `2 - 3` has no answer in a `u32`.

If the compiler can work out that there will be an overflow, it is a compile error, and not a panic:

```rust
let rest: u32 = 2 - 3; // Error: this arithmetic operation will overflow
```

If overflow is expected, choose a method that says what should happen:

```rust
255_u8.wrapping_add(1); // => 0
255_u8.saturating_add(1); // => 255
2_u32.abs_diff(3); // => 1
```

There is also `checked_add`, which returns an [Option][concept-options].

## Useful methods

[`f64`][ref-std-f64] has methods for rounding, among many others:

```rust
2.5_f64.floor(); // => 2.0
2.5_f64.ceil(); // => 3.0
2.5_f64.round(); // => 3.0
2.75_f64.trunc(); // => 2.0
9.0_f64.sqrt(); // => 3.0
2.0_f64.powi(10); // => 1024.0
```

The results are still floating-point numbers.

Integers have some too:

```rust
(-5_i32).abs(); // => 5
2_i32.pow(10); // => 1024
3_i32.min(8); // => 3
```

A minus sign is worked out after a method call, so `-5_i32.abs()` is `-5`: write the parentheses.

[concept-conversions]: https://exercism.org/tracks/rust/concepts/conversions
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-vectors]: https://exercism.org/tracks/rust/concepts/vectors
[ref-book-floats]: https://doc.rust-lang.org/book/ch03-02-data-types.html#floating-point-types
[ref-book-numbers]: https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-types
[ref-book-operations]: https://doc.rust-lang.org/book/ch03-02-data-types.html#numeric-operations
[ref-reference-as]: https://doc.rust-lang.org/reference/expressions/operator-expr.html#type-cast-expressions
[ref-std-f64]: https://doc.rust-lang.org/std/primitive.f64.html
[ref-std-i32]: https://doc.rust-lang.org/std/primitive.i32.html
[web-floating-point]: https://0.30000000000000004.com/
