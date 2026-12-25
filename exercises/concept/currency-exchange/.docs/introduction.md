# Introduction

## Numbers

### Types of number

Rust has several types for whole numbers, called *integers*.
Two of them are:

- `i32`, for numbers that may be negative;
- `u32`, for numbers that are never negative, such as a count.
  The `u` stands for *unsigned*.
  If a subtraction would give a negative `u32`, the program stops with an error.

The 32 is the size in bits.
So `i64` and `u64` are for larger numbers, and `u8` and `u16` for smaller ones: the largest `u8` is 255.

`f64` is the type of numbers with a fractional part, called *floating-point numbers*.
Write them with a decimal point, even if the fraction is zero, as in `2.0`.

### Arithmetic

`+`, `-`, `*` and `/` work on every type of number, but both sides must have the same type:

```rust
7.5 + 1.0; // => 8.5
7.0 / 2.0; // => 3.5
```

```rust
7.5 + 1; // Error: cannot add an integer to a float
```

Dividing integers gives an integer, and the rest is thrown away.
`%` gives that rest, the *remainder*:

```rust
7 / 2; // => 3
7 % 2; // => 1
```

### Conversion

`as` converts a number to another type:

```rust
let boxes: u32 = 3;
boxes as f64; // => 3.0
boxes as f64 * 1.5; // => 4.5
```

`as` is worked out before `*` and the other arithmetic operators, so the second line needs no parentheses.

From a floating-point number to an integer, `as` cuts off the fraction, without rounding:

```rust
3.99 as u32; // => 3
(1.5 + 2.4) as u32; // => 3
```
