# Design

## Goal

Teach the `error-propagation` concept: `?` on `Result` and `Option`.

## Learning objectives

- Use `?` to stop at the first error.
- Convert errors with `map_err`, and an `Option` with `ok_or`.
- Return `Ok(())` from a function that only checks something.
- Use `?` in a loop, and in a function that returns an `Option`.
- Make changes only after all the checks.

## Out of scope

- `From` and `Box<dyn Error>`, which only `about.md` covers.

## Notes for maintainers

- In the Gleam version, the rules are functions that are passed as arguments.
  Closures come later in this syllabus, so the rules are methods here.
- The introduction explains `|_|` in one sentence, for `map_err`.

## Concepts

- `error-propagation`

## Prerequisites

- `results`
- `methods`
