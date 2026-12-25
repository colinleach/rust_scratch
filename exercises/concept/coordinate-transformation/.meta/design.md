# Design

## Goal

Teach the `closures` concept: writing, passing and returning functions as values.

## Learning objectives

- Return a closure that captures its variables with `move`.
- Take a closure as an argument, and call it.
- Combine two closures into one.
- Return a closure that changes a value of its own.

## Out of scope

- `FnOnce`, and `Box<dyn Fn>`, which only `about.md` covers.
- `map` and similar methods, which belong to `iterators`.

## Notes for maintainers

- `todo!()` cannot be the body of a function that returns `impl Fn`, so the stubs return a closure with a `todo!` in it.
- The task of the Clojure version that remembers results was replaced by the pen, since hash maps and options are not prerequisites.

## Concepts

- `closures`

## Prerequisites

- `tuples`
- `slices`
