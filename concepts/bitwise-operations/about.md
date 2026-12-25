# About

A computer stores a number as a row of *bits*, each of them 0 or 1.
The [bitwise operators][wiki-bitwise] work on these bits, for example to pack several small values into one number, or to read data from a file or a device.

They are used mostly on unsigned types.
A `u8` has 8 bits, and is also called a *byte*.

## Writing numbers in other bases

The prefixes `0b`, `0x` and `0o` stand for binary, hexadecimal (base 16) and octal (base 8).
Each hexadecimal digit stands for four bits:

```rust
0b1010_0101; // => 165
0xA5; // => 165
0o17; // => 15
```

To see a number in another base, use a format such as `{:08b}`, which [String Formatting][concept-string-formatting] explains:

```rust
println!("{:08b} {:x}", 165, 165); // => 10100101 a5
```

## Operators

| Operator | Name         | A bit of the result is 1 if              |
| -------- | ------------ | ---------------------------------------- |
| `&`      | and          | both bits are 1                          |
| `\|`     | or           | at least one of the bits is 1            |
| `^`      | exclusive or | the two bits differ                      |
| `!`      | not          | the bit was 0                            |

```rust
println!("{:04b}", 0b1100 & 0b1010); // => 1000
println!("{:04b}", 0b1100 | 0b1010); // => 1110
println!("{:04b}", 0b1100 ^ 0b1010); // => 0110
println!("{:08b}", !0b0000_1111_u8); // => 11110000
```

`!` is the same operator as for [booleans][concept-booleans].
Python and JavaScript write it `~`, which Rust does not have.

## Masks

A [*mask*][wiki-mask] is a number that picks out some of the bits of another:

| Task                               | Expression      |
| ---------------------------------- | --------------- |
| keep only the bits in the mask     | `value & mask`  |
| set the bits in the mask to 1      | `value \| mask` |
| clear the bits in the mask to 0    | `value & !mask` |
| flip the bits in the mask          | `value ^ mask`  |

`1 << n` makes a mask for the single bit at position `n`, counting from 0 on the right.

```rust
let value: u8 = 0b0110;
(value & (1 << 2)) != 0; // => true
```

Flipping the same bits twice gives back the first value.

## Shifts

`<<` moves the bits to the left, and `>>` to the right.
Bits that move past the end are lost:

```rust
println!("{:08b}", 0b1100_0011_u8 << 2); // => 00001100
println!("{:08b}", 0b1100_0011_u8 >> 2); // => 00110000
```

As long as no 1 is lost, `<< n` multiplies by 2 to the power `n`, and `>> n` divides by it.

On an unsigned number, zeros fill the places that become free.
On a signed number, `>>` fills them with copies of the leftmost bit, which is 1 for [negative numbers][wiki-twos-complement], so the sign stays the same:

```rust
-8_i32 >> 1; // => -4
```

Moving by the number of bits that the type has, or more, counts as [overflow][ref-reference-overflow], and is a panic while you test:

```rust
fn shifted(places: u32) -> u8 {
    1 << places
}

shifted(8); // Panics: attempt to shift left with overflow
```

[Numbers][concept-numbers] explains what overflow does in a release build.

## Order of operations

`!` comes first, then the arithmetic operators, the shifts, `&`, `^`, `|`, and only then the [comparisons][concept-conditionals].
So `value & mask == 0` means `(value & mask) == 0`, unlike in C and JavaScript.
Few readers know this order by heart, so parentheses are a kindness.

## Useful methods

```rust
0b1011_u8.count_ones(); // => 3
0b0001_0000_u8.leading_zeros(); // => 3
0b0001_0000_u8.trailing_zeros(); // => 4
0b1000_0001_u8.rotate_left(1); // => 3
```

`rotate_left` and `rotate_right` bring the bits that move past one end back in at the other.

[concept-booleans]: https://exercism.org/tracks/rust/concepts/booleans
[concept-conditionals]: https://exercism.org/tracks/rust/concepts/conditionals
[concept-numbers]: https://exercism.org/tracks/rust/concepts/numbers
[concept-string-formatting]: https://exercism.org/tracks/rust/concepts/string-formatting
[ref-reference-overflow]: https://doc.rust-lang.org/reference/expressions/operator-expr.html#overflow
[wiki-bitwise]: https://en.wikipedia.org/wiki/Bitwise_operation
[wiki-mask]: https://en.wikipedia.org/wiki/Mask_(computing)
[wiki-twos-complement]: https://en.wikipedia.org/wiki/Two%27s_complement
