# Instructions

A friend has sent you a message with an important secret.
To keep others from reading it, the friend has scrambled it by changing its bits.
You are to write the functions that help to decrypt it.

Each value is a `u8`, a number of 8 bits.
Rust shows a number in base ten, so the examples also give the binary form of each result.

## 1. Shift back the bits

The first step is to undo a shift, by moving the bits back to the right.

Complete the function `shift_back`.
It takes a value and a number of places, from 0 to 7.
It returns the value moved that many places to the right, with zeros coming in on the left.

```rust
shift_back(0b1001_0110, 2); // => 37
```

In binary, the result is `0b0010_0101`.

## 2. Set some bits

Complete the function `set_bits`.
It takes a value and a mask.
It returns the value with a 1 in every position where the mask has a 1, and the other bits unchanged.

```rust
set_bits(0b0110, 0b0101); // => 7
```

In binary, the result is `0b0111`.

## 3. Flip specific bits

Complete the function `flip_bits`.
It takes a value and a mask.
It returns the value with every bit turned over where the mask has a 1, and the other bits unchanged.

```rust
flip_bits(0b1100, 0b0101); // => 9
```

In binary, the result is `0b1001`.

## 4. Clear specific bits

Complete the function `clear_bits`.
It takes a value and a mask.
It returns the value with a 0 in every position where the mask has a 1, and the other bits unchanged.

```rust
clear_bits(0b0110, 0b0101); // => 2
```

In binary, the result is `0b0010`.

## 5. Check a single bit

Complete the function `is_bit_set`.
It takes a value and a position, from 0 to 7, where 0 is the rightmost bit.
It returns `true` if the bit at that position is 1, and `false` if it is 0.

```rust
is_bit_set(0b0101, 2); // => true
is_bit_set(0b0101, 1); // => false
```

## 6. Decrypt a number

Your friend has now told you how each number of the message was scrambled.
To undo it, do these steps in order:

1. clear the two leftmost bits, which are only noise;
2. flip the four bits in the middle;
3. shift the result back by two places.

Complete the function `decrypt`.
It takes a scrambled number, and returns the decrypted one.

```rust
decrypt(0b1101_0011); // => 11
```

In binary, the result is `0b0000_1011`.
