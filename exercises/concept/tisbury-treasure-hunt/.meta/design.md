# Design

## Goal

Teach the `tuples` concept: grouping values, taking them apart, and matching on several values.

## Learning objectives

- Get a value by its position.
- Take a tuple apart with a pattern, also a nested one.
- Return a tuple.
- Compare tuples.
- Match on a tuple.

## Out of scope

- The unit type and tuples in parameters' patterns, which only `about.md` covers.

## Notes for maintainers

- `get_coordinate` and `combine_entries` return `String`, since returning a `&str` out of a tuple of several would need named lifetimes.
- The combined entry has no coordinate, unlike on other tracks, to keep the tuple small.

## Concepts

- `tuples`

## Prerequisites

- `pattern-matching`
