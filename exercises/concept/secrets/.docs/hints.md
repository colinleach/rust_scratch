# Hints

## General

- The [Bitwise Operations concept][concept-bitwise-operations] has a table of the operators.
- Write the value and the mask in binary, one above the other, and look at one column at a time.
- A failed test shows its values in base ten, so convert them to binary before you compare them.
- The Rust reference has more [examples][ref-reference-arithmetic].

## 1. Shift back the bits

- One of the two shift operators moves bits to the right.

## 2. Set some bits

- A bit of the result is 1 if it is 1 in the value, or in the mask, or in both.

## 3. Flip specific bits

- Where the mask has a 0, the bit stays the same, and where it has a 1, the bit changes.
  Which operator does this?

## 4. Clear specific bits

- Think of the opposite: which bits do you want to keep?
- An operator that turns over every bit of the mask gives you a mask of the bits to keep.

## 5. Check a single bit

- Make a mask with a single 1 in the right position, by shifting.
- Keep only that bit of the value, then compare the result with a number.

## 6. Decrypt a number

- Every step is one of the earlier functions.
- Write each mask in binary, with all 8 digits.

[concept-bitwise-operations]: https://exercism.org/tracks/rust/concepts/bitwise-operations
[ref-reference-arithmetic]: https://doc.rust-lang.org/reference/expressions/operator-expr.html#arithmetic-and-logical-binary-operators
