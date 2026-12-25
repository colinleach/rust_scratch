# Design

## Goal

Teach the `references` concept: borrowing a value to read it or to change it.

## Learning objectives

- Take a shared reference, and read its value with `*`.
- Take a mutable reference, and change its value.
- Work with two mutable references at the same time.
- Pass a reference on to another function.
- Know where `*` is not needed.

## Out of scope

- Returning references, which belongs to `lifetimes`.
- `nil`, structs and maps, which the Go version uses.

## Notes for maintainers

- `&u32` is not what one would write in practice, since `u32` is `Copy`.
  It keeps the first task as simple as possible.

## Concepts

- `references`

## Prerequisites

- `ownership`
- `loops`
