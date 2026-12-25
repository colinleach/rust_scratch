# Design

## Goal

Teach the `numbers` concept: integers and floating-point numbers as separate types, and conversion between them.

## Learning objectives

- Use `f64` and `u32` in signatures and calculations.
- Divide floating-point numbers, and integers, and know how the results differ.
- Convert between number types with `as`, in both directions.
- Know that `as` cuts off a fraction.

## Out of scope

- Comparisons, and so any check of the arguments.
- Overflow, the other integer types and rounding methods, which only `about.md` covers.

## Notes for maintainers

- Amounts are never negative, and the tests avoid values where rounding errors could change a number of bills.

## Concepts

- `numbers`

## Prerequisites

- `booleans`
