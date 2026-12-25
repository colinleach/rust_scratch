# Design

## Goal

Teach the `reference-counting` concept: values with several owners.

## Learning objectives

- Create an `Rc`, and share its value by cloning the pointer.
- Know that the value lives as long as its last owner.
- Read the count, and compare pointers.
- Use `Weak` for a pointer that does not own the value.

## Out of scope

- Changing a shared value, which belongs to `interior-mutability`.
- `Arc`, which belongs to `shared-state`.
- Cycles, which only `about.md` covers.

## Notes for maintainers

- The C++ version also has artifacts with a single owner, which are left out here, since `boxes` covers this.

## Concepts

- `reference-counting`

## Prerequisites

- `boxes`
