# Design

## Goal

Teach the `strings` concept: `&str` and `String`, and the most common methods.

## Learning objectives

- Take a `&str`, and return a `&str` or a `String`.
- Look at text with `starts_with`, `len` and `==`.
- Pick out a part of a string with a range.
- Make new text with `to_lowercase`, `to_string` and `+`.

## Out of scope

- Ownership and references, which have concepts of their own; `&str` is treated as one type.
- `find` and `split_once`, which return an `Option`.
- `format!`, which belongs to `string-formatting`.
- Single characters, which belong to `chars`.

## Notes for maintainers

- Slices use a range without an end, which the introduction explains, since `ranges` is not a prerequisite.

## Concepts

- `strings`

## Prerequisites

- `conditionals`
