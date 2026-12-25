# Design

## Goal

Teach the `vectors` concept: creating, reading and changing a `Vec`.

## Learning objectives

- Get and replace a value by its position.
- Add and remove values with `push`, `pop`, `insert` and `remove`.
- Use `len`.
- Build a vector in a loop.
- Know when a function takes `&[T]`, `&mut [T]` or `&mut Vec<T>`.

## Out of scope

- Loops over a vector and parts of vectors, which belong to `slices`.
- `Option`, so the result of `pop` is thrown away.
- Arrays and capacity, which only `about.md` covers.

## Notes for maintainers

- The signatures use slices where `clippy` asks for them, and the introduction explains the types in one table.

## Concepts

- `vectors`

## Prerequisites

- `references`
- `ranges`
