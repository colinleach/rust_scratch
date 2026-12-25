# Design

## Goal

Teach the `threads` concept: running code in several threads, and getting their results.

## Learning objectives

- Spawn threads that own their data, and join them.
- Start all the threads before joining them.
- Deal with a thread that has panicked.
- Borrow data in a scope.
- Send results through a channel.

## Out of scope

- Shared state with `Arc` and `Mutex`, which belongs to `shared-state`.

## Notes for maintainers

- The Factor version protects a shared tally with a lock.
  Here a channel does this job.
- The tests cannot see whether threads are used, and must not depend on timing.
- The introduction has a channel with a single sender, so that students find out about the first one themselves.
- If the first sender is not dropped, `load_cargo` never returns, and the whole run times out.

## Concepts

- `threads`

## Prerequisites

- `iterators`
- `reference-counting`
- `results`
