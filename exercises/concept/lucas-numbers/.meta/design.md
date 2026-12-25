# Design

## Goal

Teach the `implementing-iterators` concept: writing `next` for one's own type, and using the other methods.

## Learning objectives

- Choose the state that an iterator needs.
- Implement `next` for an endless series, and for one that ends.
- Cut an endless series off with `take` and `take_while`.

## Out of scope

- `IntoIterator`, `successors` and `from_fn`, which only `about.md` covers.

## Notes for maintainers

- `lucas_numbers` is a function and not `Lucas::new`, since `clippy` would then ask for an implementation of `Default`.
- A solution that uses `filter` in task 3 runs into an overflow.

## Concepts

- `implementing-iterators`

## Prerequisites

- `traits`
- `iterators`
