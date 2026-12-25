# Design

## Goal

Teach the `basics` concept: enough Rust to understand the files of an Exercism exercise, and to complete its functions.

## Learning objectives

- Write the body of a function whose last expression is its result.
- Use parameters, and `+`, `-` and `*` on `i32` values.
- Call a function, with and without arguments.
- Name a value with `let`.
- Replace a `todo!()` placeholder with working code.

## Out of scope

- Division and `%`, other number types, and conversions, which belong to `numbers`.
- Booleans, conditionals and `mut`.
- Text, beyond the placeholder's message.
- `const`, `return` and shadowing, which only `about.md` covers.

## Concepts

- `basics`: functions, expressions and statements, `let`, `i32` arithmetic, comments, and the exercise files.

## Prerequisites

There are no prerequisites.

## Notes for maintainers

- `expected_minutes_in_oven` is a function, not a `const`, since a `todo!()` in a constant stops the compilation.
- `let` is taught, shown by the exemplar, and optional in every task.
- The stub gives the signatures, so students complete functions but do not write a whole one.
- The expected oven time is 40 minutes, as on most tracks; `julia/lasagna` uses 60.
