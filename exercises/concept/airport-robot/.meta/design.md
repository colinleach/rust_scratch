# Design

## Goal

Teach the `traits` concept: defining methods for a trait, and writing functions for all the types that have it.

## Learning objectives

- Use a parameter of type `impl Trait`, and one with a trait bound.
- Implement a trait for a type, and write such a block from scratch.
- Define a default method, and replace it for one type.
- Implement a trait for a generic type with a bound.

## Out of scope

- Associated types, which later concepts cover.
- Trait objects, which have a concept of their own.

## Notes for maintainers

- The tests define greeters of their own, so the trait is given in the stub.
- `Portuguese` has no `impl` block in the stub, and the tests use it only through `welcome_from_lisbon`.
- The stub for `Loud` has no `farewell`, so that students see what a default method can hide.

## Concepts

- `traits`

## Prerequisites

- `generics`
- `string-formatting`
