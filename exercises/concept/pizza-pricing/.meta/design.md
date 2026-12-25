# Design

## Goal

Teach the `boxes` concept: `Box`, and types that contain themselves.

## Learning objectives

- Define a recursive enum with `Box`.
- Put a value into a box, and take it out.
- Write a recursive method that goes through the boxes.

## Out of scope

- Trait objects, which have a concept of their own.
- Trees and linked lists, which only `about.md` covers.

## Notes for maintainers

- The student defines the recursive variants, so the tests build pizzas only with the methods of task 1.
  They check the names of the variants with `{:?}`, which does not show the boxes.

## Concepts

- `boxes`

## Prerequisites

- `options`
- `methods`
- `slices`
