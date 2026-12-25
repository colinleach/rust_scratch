# Design

## Goal

Teach the `entry-api` concept: changing a value in a map, whether or not its key is there.

## Learning objectives

- Count with `entry` and `or_insert`.
- Add a value only if it is missing.
- Treat a present and a missing value differently, with `and_modify`.
- Collect values in groups with `or_default`.
- Use the reference that an entry returns for another entry, in a map of maps.

## Out of scope

- `or_insert_with` and matching on an entry, which only `about.md` covers.

## Notes for maintainers

- `and_modify` needs a closure, which comes later in this syllabus, so the introduction explains the notation in two sentences.
- The examples of the introduction are different from the tasks on purpose, so that students have to adapt them.
- The tests cannot see whether a solution uses `entry`.

## Concepts

- `entry-api`

## Prerequisites

- `hash-maps`
