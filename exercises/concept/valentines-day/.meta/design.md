# Design

## Goal

Teach the `enums` concept: types with several variants, with and without data.

## Learning objectives

- Define variants.
- Create values of an enum.
- Match on variants, get at their data, and nest patterns.
- Return an enum, or a changed version of one.

## Out of scope

- Variants with named fields, `matches!` and numbers for variants, which only `about.md` covers.
- Methods, since `methods` is not a prerequisite.

## Notes for maintainers

- The stub has to compile together with the tests, so the student defines only two variants of `Approval`.
  The tests see these through `{:?}` and `read_answer`.

## Concepts

- `enums`

## Prerequisites

- `structs`
