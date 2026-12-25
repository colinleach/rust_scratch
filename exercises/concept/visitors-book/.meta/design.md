# Design

## Goal

Teach the `interior-mutability` concept: changing a value through a shared reference.

## Learning objectives

- Change a number in a `Cell`, and a vector in a `RefCell`, in methods with `&self`.
- Keep borrows short, to avoid a panic.
- Find out whether a value is borrowed at the moment.
- Share a changeable value between several owners.

## Out of scope

- `OnceCell`, and the types for threads, which only `about.md` covers.

## Notes for maintainers

- This is a new story, since no other track has a similar exercise.
- In task 3, borrowing the entries in an `if let` leads to a panic, which is the most common mistake with `RefCell`.

## Concepts

- `interior-mutability`

## Prerequisites

- `reference-counting`
- `results`
