# Status, decisions and deferred work

This document records where the concept syllabus stands, what was decided outside the roadmap, and what is left to do.
It is for maintainers, and is not shown on the Exercism website.
It was started on 2026-12-25.

## Where things stand

- The fork has its `CLAUDE.md`, skills and helper scripts in `scripts/`, adapted from the Idris fork.
- There is no roadmap yet: the next step is the `syllabus-design` skill.
- The 27 concepts and 11 concept exercises are upstream's, unchanged.

## Upstream's syllabus

Checked on 2026-12-25 with the `exercism/rust-test-runner` image.

- Every exemplar passes, and every stub compiles and fails at a `todo!()`.
- Three exercises teach two concepts each: `assembly-line`, `health-statistics` and `low-power-embedded-game`.
- 14 concepts have an exercise, and 13 have none.
- `csv-builder` can never unlock: its prerequisites, `strings` and `string-slices`, are not taught by any exercise.
- Most exemplars use features that their prerequisites do not teach, such as `match`, `String` and `&mut`.
- `scripts/check_concept_docs.py` reports problems in 19 of the 54 concept files, though most only leave out a definition or a semicolon.
- Almost no example shows its result in a form that can be checked.
- Many introductions are a stub of a few words.
- `concepts/planned` is upstream's list of ideas for further concepts.

## Decisions to make

These belong to the user, and `syllabus-design` should settle them.

- **What to do with each existing concept and exercise**: keep, rewrite, split, or retire.
- **The first concept**: the user's other tracks start with `basics`, taught by `lasagna`, but upstream Rust has `functions`, taught by `lucians-luscious-lasagna`.
- **The order of work**: the docs of every concept first, as for Idris, or each concept with its exercise, as for OCaml.
  The `concept-cycle` skill does the second unless told otherwise.

## Deferred work

- **Rust is not installed locally**, and the image has no `clippy` or `rustfmt`, so formatting and lints are not checked.
- **The test runner** gives no `task_id`, so the website cannot group tests by task.
