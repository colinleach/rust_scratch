# Design

## Goal

Teach the `bitwise-operations` concept: operators on the bits of unsigned numbers.

## Learning objectives

- Read and write numbers in binary.
- Use `&`, `|`, `^`, `!`, `<<` and `>>` on a `u8`.
- Make a mask for a single bit, and test it.
- Combine several operations.

## Out of scope

- Signed numbers, hexadecimal, rotation and counting bits, which only `about.md` covers.

## Notes for maintainers

- The positions and shifts are at most 7, since more would be a panic.
- In task 6, every step changes the result, so a test fails if one is left out.
- Task 6 uses the earlier functions, but a solution with operators passes too.

## Concepts

- `bitwise-operations`

## Prerequisites

- `conditionals`
