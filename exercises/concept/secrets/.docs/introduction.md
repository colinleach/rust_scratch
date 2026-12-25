# Introduction

## Bitwise Operations

A computer stores a number as a row of *bits*, each of them 0 or 1.
The *bitwise operators* work on these bits.
They are used mostly on unsigned types: a `u8` has 8 bits, and is also called a *byte*.

### Binary numbers

A number can be written in binary, with the prefix `0b`.
It is still an ordinary number, and is shown in base ten:

```rust
0b1010; // => 10
0b0000_0011; // => 3
```

The underscore only makes it easier to read.
The rightmost bit is at position 0.

### Operators

| Operator | Name         | A bit of the result is 1 if   |
| -------- | ------------ | ----------------------------- |
| `&`      | and          | both bits are 1               |
| `\|`     | or           | at least one of the bits is 1 |
| `^`      | exclusive or | the two bits differ           |
| `!`      | not          | the bit was 0                 |

```rust
0b1100 & 0b1010; // => 8
0b1100 | 0b1010; // => 14
0b1100 ^ 0b1010; // => 6
!0b0000_1111_u8; // => 240
```

In binary, the results are `1000`, `1110`, `0110` and `1111_0000`.
In the last line, `_u8` at the end gives the number's type, since `!` turns over every bit that the type has.

### Shifts

`<<` moves the bits to the left, and `>>` to the right:

```rust
0b0011 << 2; // => 12
0b1100_u8 >> 3; // => 1
```

In binary, the results are `1100` and `0001`.
On an unsigned number, zeros fill the places that become free.
Bits that move past the end are lost.

Both sides of the other operators have the same type, but the number of places may have another one than the number that is shifted.

`1 << n` is a number with a single 1, at position `n`.

### Comparing the result

Comparisons work as usual, but use parentheses around the bitwise part, to make the order clear:

```rust
(0b1100 & 0b0100) != 0; // => true
```
