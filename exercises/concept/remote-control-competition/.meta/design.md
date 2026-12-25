# Design

## Goal

Teach the `trait-objects` concept: working with values of different types that have the same trait.

## Learning objectives

- Use a `&mut dyn Trait` parameter.
- Return a `Box<dyn Trait>`, with a type that is chosen at run time.
- Change and compare values in a slice of trait objects.

## Out of scope

- Dyn compatibility, and a comparison with enums, which only `about.md` covers.

## Notes for maintainers

- The Java version also sorts the production cars, which belongs to `ordering` here.
- The tests add a third kind of car, so a solution cannot depend on the two given types.

## Concepts

- `trait-objects`

## Prerequisites

- `traits`
- `boxes`
