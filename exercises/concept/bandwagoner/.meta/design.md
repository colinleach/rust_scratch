# Design

## Goal

Teach the `structs` concept: defining a struct, creating values, and reading and changing fields.

## Learning objectives

- Define the fields of a struct.
- Create a value, with the short form for fields.
- Read fields through a shared reference, also those of a struct inside another.
- Change a field through a mutable reference.
- Use `..` to keep the other fields.
- Know what `Debug`, `Clone` and `PartialEq` allow.

## Out of scope

- Methods, which are the next concept.
- Tuple structs, `Default` and patterns, which only `about.md` covers.

## Notes for maintainers

- The stub has to compile together with the tests, so `Coach` and `Team`, whose fields the tests use, are complete.
  The student defines only the fields of `Stats`.
  The tests see these through `{:?}`, so they check the names of the fields.

## Concepts

- `structs`

## Prerequisites

- `references`
