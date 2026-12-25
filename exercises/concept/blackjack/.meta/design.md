# Design

## Goal

Teach the `pattern-matching` concept: `match` on strings and numbers.

## Learning objectives

- Match on literals, and share an arm between several patterns.
- Match on ranges of numbers.
- Use `_` for everything else, and know why it is needed.
- Add a guard to a pattern.

## Out of scope

- Patterns that take values apart, which belong to `tuples`, `structs` and `enums`.
- `@` and `matches!`, which only `about.md` covers.

## Notes for maintainers

- `hand_name` and `first_turn` return `&'static str`, because there is no single `&str` parameter for the compiler to choose.
  The introduction explains this in two sentences.

## Concepts

- `pattern-matching`

## Prerequisites

- `strings`
