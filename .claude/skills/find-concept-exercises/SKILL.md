---
name: find-concept-exercises
description: Search the other Exercism tracks for concept exercises and concept docs that teach a given concept, and recommend which to adapt for the Rust track. Use when asked which tracks have an exercise for a concept, what another track did for it, or where to start on a new Rust concept.
---

# Find Existing Concept Exercises

`../../exclones/` (that is, `/home/colin/Dropbox/code/exclones/`) holds read-only clones of every Exercism track.
Its `CLAUDE.md` describes the layout.

## Look at home first

Rust itself has 11 concept exercises and 27 concepts from upstream, in this repository, and `concepts/planned` lists more ideas.
Check whether one of them already covers the concept, and whether the roadmap says to keep or rework it.

## Search the index

Two index files sit at the top of `../../exclones/`:

- `concept_exercises.md`: one line per concept, `concept [N]: track/exercise, ...`.
  Search it with `grep -i '^<slug>' concept_exercises.md`.
- `concept_exercises.tsv`: one row per exercise, with columns `track`, `exercise`, `status`, `concepts`.

Concept slugs are kept as each track spells them (`string` and `strings` are separate entries).
Keep searches loose: try singular and plural, synonyms (`option` / `maybe` / `nullability` / `nil`, `enums` / `custom-types` / `variants` / `discriminated-unions`, `traits` / `interfaces` / `type-classes` / `protocols`, `closures` / `anonymous-functions` / `lambdas`, `references` / `pointers`, `vec` / `vectors` / `arrays` / `lists`), and a partial match.

If the index looks stale, it can be refreshed with `./update-all.sh && python3 concept_exercises.py` in `../../exclones/`; ask before running it, since it pulls every clone.

## Read the content, not only the slug

For each promising candidate, read `exercises/concept/<exercise>/.docs/instructions.md` and `.meta/design.md` in that track.
The syllabi in `../idris_scratch/`, `../ocaml_scratch/`, `../j_scratch/`, `../d_scratch/`, `../ballerina_scratch/`, `../scheme_scratch/`, `../free-pascal_scratch/` and `../fortran_scratch/` (`concepts/` and `exercises/concept/` in each) are other sources, and newer than their clones.
Many tracks reuse the same story (`lasagna`, `log-levels`, `mixed-juices`, `cars-assemble`).
A story that fits Rust matters more than an exact slug match.

Also note whether the candidate teaches one concept or several: the Rust syllabus keeps one concept per exercise.

## What to return

1. A short table of candidates: track, exercise, concepts taught, status (`wip`, `beta`, ...).
2. A recommendation of which to adapt, and why.
   Prefer Julia and R for stories, in the user's own style, and Cairo, Gleam, Swift, C++, OCaml and Idris for content.
   Flag exercises that teach several concepts at once, since they would need splitting, and stories that depend on something Rust makes awkward: class hierarchies, exceptions, default or variable arguments, values of mixed types in one list, linked structures with shared parts, or strings indexed by character.
   Flag, too, any task whose point is a runtime error that Rust rules out when it compiles, such as a missing value or a type mismatch: it may fit `Option` or `Result` better.
   A story that already has a website icon saves requesting one.
