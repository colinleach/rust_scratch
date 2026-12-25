# Design

## Goal

Teach the `generics` concept: functions, structs and methods with type parameters.

## Learning objectives

- Write methods of a generic struct.
- Move a value of an unknown type, or return a reference to it.
- Use a method with a type parameter of its own.
- Write generic functions, one of them with its whole signature.

## Out of scope

- Trait bounds, which belong to `traits`.
- Generic enums, and numbers as parameters, which only `about.md` covers.

## Notes for maintainers

- The stub has to compile together with the tests, so the type parameters in most signatures are given.
  `swap_treasures` is missing from the stub, and the tests use it only through `trade_jewel`, so they cannot see whether it is generic.
- Nothing can be shown of a value of type `T`, so the messages in the stub give its size in bytes.
- One test uses a type without any traits, so a solution that needs `Clone` or `Debug` does not compile.

## Concepts

- `generics`

## Prerequisites

- `options`
- `methods`
- `slices`
