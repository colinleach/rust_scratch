---
name: syllabus-design
description: Propose an ordered syllabus of concepts and concept exercises for the Exercism Rust track, based on the existing Rust concepts and the syllabi of other tracks. Use when asked to plan, outline, extend or reorder the Rust syllabus, to decide what to do with an existing concept or exercise, or to decide which concept comes next.
---

# Syllabus design

This never starts from a blank sheet.
Rust has a syllabus already, though a poor one, and many other tracks have one too.

## What Rust has

- `concepts[]` and `exercises.concept[]` in `config.json`: 27 concepts and 11 exercises, switched off because of their quality.
- `concepts/planned`: upstream's list of further ideas.
- `docs/learning-path-development/STATUS.md`: what is wrong with them, and the decisions to make.
- The `practices` of the practice exercises in `config.json`, which name these concepts, so renaming or removing a concept means changing them too.

The plan must account for **every** existing concept and exercise: keep, rewrite, split, or retire.
Keep the slug and `uuid` of one that is kept or rewritten.
Retire an exercise by setting its `status` to `deprecated`, not by deleting it.

## Tracks to copy from, best first

Clones are under `../../exclones/<track>/`; read `config.json` (`concepts[]` and `exercises.concept[]`) and `concepts/`.

1. **Julia** and **R**: the user wrote most of these, so they show the user's style, and how they keep to one concept per exercise.
2. **Idris** and **OCaml**, in `../idris_scratch/` and `../ocaml_scratch/`: finished syllabi by the user, for typed languages with pattern matching.
   Their `docs/learning-path-development/` show the planning documents.
   **D** and **Free Pascal**, in `../d_scratch/` and `../free-pascal_scratch/`, are finished too, for compiled languages with mutation and explicit memory.
3. **Cairo**: its syntax comes from Rust, and it is the only track with exercises on ownership and on traits.
   Some of its exercises are taken from Rust's, and several teach more than one concept.
4. **Gleam**, **Swift**, **C++** and **Go**: for custom types, `Result`, generics, closures, pointers and references.

To see which tracks teach a concept, use the `find-concept-exercises` skill or `../../exclones/concept_exercises.md`.
The chapters of [The Rust Programming Language](https://doc.rust-lang.org/book/) and [Rust by Example](https://doc.rust-lang.org/rust-by-example/) are good checks that nothing is missing.

## Rules

These are enforced by `bin/configlet lint` or `scripts/check_prerequisites.py`, or are track policy:

- Concepts and concept exercises are strictly 1:1, as on the user's other tracks: each exercise teaches exactly one concept, and each concept is taught by at most one exercise (none, if it is docs only).
- Exactly one exercise has no `prerequisites`: the first.
  On the user's other tracks it is `lasagna`, which teaches `basics`.
  Rust has `lucians-luscious-lasagna`, which teaches `functions`; ask the user which to use, unless `STATUS.md` records the answer.
- Every other exercise has one or more `prerequisites`, each of them a concept taught by some other exercise.
- The prerequisite graph has no cycles.
- Each exercise must be solvable with its own concept plus those up its prerequisite chain.

## Rust-specific constraints

- Everything must run in the test runner, on stable features of edition 2024: see **Rust** in `CLAUDE.md`.
- The first concept needs: `fn` with parameter and return types, the last expression as the result, integer arithmetic, `let`, comments, `pub`, and what `todo!()` in the stub means.
- **Ownership is what makes Rust hard**, and it leaks into everything that uses `String` or `Vec`.
  Decide early where moves, `&` and `&mut` are taught, and give them separate concepts.
  Before that point, exercises can use only `Copy` types, such as numbers, `bool` and `char`, and string literals.
- `&str` appears in the signature of almost any exercise about text, so either references come before strings, or the first strings concept explains `&str` as a whole, without explaining `&`.
- `match` must be exhaustive, so enums and `match` belong close together, and `Option` and `Result` come after both.
- `for` loops over a collection, closures and iterators depend on each other in people's minds, but not in the language: put them in small steps.
- Generics come before traits as bounds; traits before trait objects; lifetimes only after references, structs and generics.
- A test cannot show that something fails to compile.
  A concept that is only about what the compiler rejects needs signatures in the stub that force the student to meet the rule.
- Concepts with no testable behaviour of their own, such as modules, `unsafe` and macros, may be better as docs only.
- Smart pointers, threads and `async` come last; `async` has no runtime in the standard library, so check what the runner's crates allow.

## What to produce

The plan lives in `docs/learning-path-development/LEARNING_PATH_ROADMAP.md`, which the other skills read.
If it exists, read it first, and propose changes to it rather than starting again.

1. Show the proposal as an ordered table with the columns: concept slug, exercise slug, prerequisites, source track/exercise to adapt, and status (existing, rewrite, split, new).
   Add a list of the existing concepts and exercises that are to be retired, each with a reason.
2. Once the user agrees, or straight away if they asked not to be consulted, write it into the roadmap: a section on design principles, one on open questions, and `## Concepts`, with one entry per concept, in syllabus order, in exactly this format, which the `flowchart` skill and `scripts/check_prerequisites.py` parse:

   ```markdown
   ### `booleans`

   - **Prerequisites**: `functions`
   - **Teaches**: ...
   - **Concept Exercise**: *Annalyn's Infiltration* (`annalyns-infiltration`, existing story, from `julia/annalyns-infiltration`): ...
   - **Note**: (only where needed, such as what happens to upstream's version)
   ```

   The first concept has `- **Prerequisites**: None`, and a concept without an exercise has `- **Concept Exercise**: None: docs only`.
   A concept has ` ✅` at the end of its heading once its docs meet the standard of `CLAUDE.md`, so upstream's concepts start **without** one.
   Do not change what an entry marked ✅ teaches without changing its docs to match.
   Record undecided choices under **Open questions**, and decisions about the way of working in `STATUS.md`.
3. After changing the roadmap, run the `flowchart` skill to regenerate `docs/learning-path-development/flowchart.md`, and `scripts/check_prerequisites.py`.
   Its errors are the list of differences between the plan and upstream's `config.json`: they should go down as the work goes on.
