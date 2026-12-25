# Design

## Goal

Teach the `modules` concept: dividing code into modules, and deciding what is public.

## Learning objectives

- Use types with the same name from different modules.
- Work with private fields, and know why they are private.
- Use private parts of an outer module from an inner one.
- Write a module, and bring in a name from outside with `use`.

## Out of scope

- Re-exports, and modules in files of their own, which only `about.md` covers.

## Notes for maintainers

- The tests cannot see whether there is a module `referee`, or whether the fields are still private.
- The motors derive `PartialEq` only so that the compiler does not warn about unused fields in the stub.

## Concepts

- `modules`

## Prerequisites

- `methods`
- `options`
