# Design

## Goal

Teach the `iterators` concept: chains of iterator methods in place of loops.

## Learning objectives

- Start with `iter`, and end with `collect`, `sum` or `all`.
- Transform values with `map`, and choose some with `filter`.
- Use `enumerate` and `zip`, and take tuples apart in a closure.
- Tell `collect` and `sum` which type to make.

## Out of scope

- `fold`, which is the next concept.
- `into_iter`, `iter_mut` and the other adapters, which only `about.md` covers.

## Notes for maintainers

- The tests cannot see whether a solution uses a loop.
- The Julia version uses a dictionary and a matrix; here, customers are tuples, since hash maps are not a prerequisite.

## Concepts

- `iterators`

## Prerequisites

- `closures`
