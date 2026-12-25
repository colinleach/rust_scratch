# Design

## Goal

Teach the `ownership` concept: values that move, values that are copied, and `clone`.

## Learning objectives

- Take a value by moving it, and give it back by returning it.
- Move values into a tuple and out of it.
- Use a value before it moves.
- Know that numbers are copied.
- Use `clone` where two values are really needed.

## Out of scope

- References, which are the next concept.
- `drop` and changing a value, which only `about.md` covers.

## Notes for maintainers

- The signatures make the point of this exercise: they take and return `String` by value.
- The tests cannot see a `clone` that is not needed.

## Concepts

- `ownership`

## Prerequisites

- `string-formatting`
- `tuples`
