# Design

## Goal

Teach the `crates` concept: using a crate, with `rand` as the example.

## Learning objectives

- Bring in functions and traits from a crate.
- Find a suitable method in a crate's documentation.
- Generate random integers and floating-point numbers, and pick random values from a slice.

## Out of scope

- Seeds, features, and choosing a crate, which only `about.md` covers.

## Notes for maintainers

- `Cargo.toml` names `rand` already, since the stub has to compile.
- The version must be one that is in the local registry of the test runner.
- The results are random, so the tests check their range and variety with thousands of draws.
  The chance that a correct solution fails is far below one in a billion.

## Concepts

- `crates`

## Prerequisites

- `modules`
- `slices`
- `chars`
