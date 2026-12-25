# Design

## Goal

Teach the `lifetimes` concept: references that are returned from functions, or kept in structs.

## Learning objectives

- Return a part of an argument without copying it.
- Read signatures with named lifetimes, and know which argument the result may come from.
- Work with a struct that holds references.
- Know the difference between a result that is tied to `self`, and one that is tied to the original text.

## Out of scope

- Bounds on lifetimes, and `'static` as a bound, which only `about.md` mentions.

## Notes for maintainers

- The stub has to compile, so the lifetimes are given.
  Two tests use a result after another argument, or the struct, is gone, and so do not compile if the signatures are changed to something weaker.
- Lengths are in bytes, which is why the lines are in English.

## Concepts

- `lifetimes`

## Prerequisites

- `generics`
- `iterators`
