---
name: add-concept-exercise
description: Write, or rewrite, a complete concept exercise for the Exercism Rust track, given a concept slug. Creates exercises/concept/<slug>/ with the stub, tests, exemplar, Cargo files and all docs, adds the entry to config.json, then verifies it. Use when asked to add, write, scaffold, rework or port a concept exercise for a concept.
---

# Add Concept Exercise

Full documentation is at <https://exercism.org/docs/building/tracks/concept-exercises>.
Follow the Markdown, wording and link style in `CLAUDE.md`: in particular, no contractions.

Upstream's 11 exercises have the right files, but not the standard of docs wanted here, so do not take their text as a model.
Once one exercise has been written or reworked with this skill, and accepted by the user, name it here as the model for the rest.
If an exercise teaches you something that this skill or `CLAUDE.md` has wrong or leaves out, correct them.

## Before starting

- The concept must already exist in `concepts/<concept>/`, in `concepts[]` of `config.json`, and with a ✅ in the roadmap.
  If it does not, follow the `add-concept` skill first.
- Each concept is taught by exactly one exercise, so check whether an entry in `exercises.concept[]` already lists this concept.
  If one does, the roadmap says whether to rework or replace it.
- Read the concept's entry in the roadmap, `docs/learning-path-development/LEARNING_PATH_ROADMAP.md`: its **Prerequisites**, **Teaches** list and **Concept Exercise** idea.
  The exercise may use only its own concept plus those up its prerequisite chain.
- Read the source exercise that the roadmap names, or find one with the `find-concept-exercises` skill.
- Read **Rust**, **Exercise layout** and **The test runner** in `CLAUDE.md`, and `docs/learning-path-development/STATUS.md`.
- Decide which items of the concept's **Teaches** list the tasks will practise.
  An exercise need not practise everything in `about.md`.
- Plan the tasks so that each adds new functions or methods, rather than changing one from an earlier task.
- The author is `colinleach`, unless the user says otherwise.

## Files to create

`scripts/new_concept_exercise.py` creates `Cargo.toml`, `.gitignore`, `.docs/introduction.md.tpl` and `.meta/config.json`, and adds the entry to `config.json`.
The rest is written by hand.

In `exercises/concept/<slug>/`, where `<snake>` is the slug in `snake_case`:

- `src/lib.rs`: the stub.
  Every name that the tests use is defined, `pub`, with its full signature, and its body is a `todo!()` that says what to do and uses every parameter:

  ```rust
  pub fn preparation_time(layers: u32) -> u32 {
      todo!("return the preparation time for {layers} layers")
  }
  ```

  The stub declares the types that the tests use, with their `derive` lines.
  A type that the tests use must exist before anything compiles, so a task cannot be to declare it, or to add a trait that the tests need, such as `Debug` or `PartialEq`.
  If only some of the stub is used at first, `#![allow(unused)]` at the top prevents warnings; say in a comment that students may remove it.
- `.meta/exemplar.rs`: the reference solution, using only the concept and its prerequisites, without the stub's `todo!()` or its comments for students.
- `tests/<snake>.rs`, in task order.
  Start each name with its task, as in `task_1_no_layers`, since the runner reports no tasks and sorts by name.
  Every test but the first has `#[ignore]`.
  Write `assert_eq!(actual, expected)`, compare floating-point results with a tolerance, and never depend on the order of a `HashMap`.
  Aim for 3 or more tests per task, including the edge cases from the instructions.
- `.docs/introduction.md.tpl`: `# Introduction`, a blank line, and `%{concept:<concept>}`.
  Generate `.docs/introduction.md` with `bin/configlet generate -e <slug> -u -y`; never edit it by hand.
- `.docs/instructions.md`: a short story, then a `## N. Title` section per task.
  Each section names the function, says what each argument means and what it returns, and shows an example with its result:

  ```rust
  preparation_time(3); // => 6
  ```

- `.docs/hints.md`: a `# Hints` heading, a `## General` section, then a section per task with the same headings as the instructions.
  Hints point towards the right idea and link to documentation, and never give a line that can be copied into the solution.
- `.meta/design.md`: the sections Goal, Learning objectives, Out of scope, Concepts, Prerequisites.
- `.meta/config.json`: `authors`, `files` (`solution`, `test` and `exemplar`), `blurb`, and `forked_from` if adapted from another track.

The entry in `exercises.concept[]` of `config.json` has `slug`, `name`, `uuid`, `difficulty`, `concepts`, `prerequisites` and `"status": "wip"`, in syllabus order.

### If the exercise exists upstream

Keep its `slug`, `uuid` and `authors`, and add `colinleach` to the authors if most of it is new, or to `contributors` if not.
Rename its tests with `task_<N>_`, add `introduction.md.tpl`, and change its `concepts` and `prerequisites` to match the roadmap.
If it taught two concepts, make sure that the roadmap says where the other one goes.

## Verify

Run each of these from the repository root, and fix anything that fails.
`scripts/check_concept_exercise.py --trials DIR <slug>` does steps 1 to 4 in one run, and `scripts/check_links.py <slug>` checks the links in the hints.
Put trial solutions in the scratchpad, never in the exercise directory.

1. The exemplar passes, without compiler warnings.
2. The stub compiles without warnings, and every test of it fails at a `todo!()`.
3. Trial solutions, as `DIR/<slug>/ok*.rs` and `bad*.rs`:
   - a few plausible mistakes, which should fail the tests that you expect;
   - a correct solution written differently from the exemplar, which should pass;
   - for each task but the last, a solution with the later tasks still at `todo!()`, as `bad_after_1.rs` and so on: only the tests of the unfinished tasks should fail;
   - for a concept that the compiler checks, such as borrowing, the mistake it is about, which should give `error`.
4. Each example in the instructions gives the result shown.
5. Each learning objective in `.meta/design.md` is taught in the introduction, and practised in a task.
6. `bin/configlet fmt -e <slug> -u -y`, then `bin/configlet lint`, `bin/configlet generate` and `scripts/check_prerequisites.py`.
   Add or correct the pattern for the concept in `FEATURES` in `scripts/check_prerequisites.py`, if one can be written.
7. Read the Rust files once for the formatting of `rustfmt` and for anything `clippy` would report, since neither can run here, unless Rust has been installed.
8. `git status` shows no `target/` directory or `Cargo.lock`, and changes only where you expect them.

## Finish

Correct the concept's entry in the roadmap if the exercise turned out different from the plan, and run the `flowchart` skill.
Summarize the exercise for the user: the tasks, the source it was adapted from, what changed, and the checks that ran.
If the story is new, mention that it needs an icon (`request-exercise-icon`), but request one only if asked.
