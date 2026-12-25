# Design

## Goal

Teach the `operator-overloading` concept: giving operators to one's own types.

## Learning objectives

- Implement `Add`, `Neg` and `Mul`, and write a block for `Sub` from scratch.
- Choose the associated type `Output`.
- Use an operator between two different types, with a result of a third.

## Out of scope

- Comparing, which belongs to `ordering`.
- `AddAssign` and operators on references, which only `about.md` covers.

## Notes for maintainers

- The C# version throws an exception when currencies are mixed.
  Here they are different types, so the compiler does this check.
- `Sub` is not in the stub, and the tests use it only through `change`.

## Concepts

- `operator-overloading`

## Prerequisites

- `traits`
