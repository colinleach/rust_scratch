# Design

## Goal

Teach the `results` concept: functions that may fail, and say why.

## Learning objectives

- Return `Ok` and `Err`, with an enum for the errors.
- Match on a `Result`, with nested patterns.
- Turn text into a number with `parse`, and deal with the failure.
- Replace an error by a default with `unwrap_or`.

## Out of scope

- `?` and `map_err`, which belong to `error-propagation`.
- Iterator methods such as `any`, which would shorten task 1.
- A list of all the broken rules.

## Concepts

- `results`

## Prerequisites

- `options`
- `chars`
